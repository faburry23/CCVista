//! Read-only SQL for scripts and user panes (PLAN 1.11): the database opened read-only,
//! only read-only statements, a row limit, a time limit, and a size limit.

use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use rusqlite::functions::FunctionFlags;
use rusqlite::hooks::{AuthAction, AuthContext, Authorization};
use rusqlite::limits::Limit;
use rusqlite::types::{Value as SqlValue, ValueRef};
use rusqlite::{Connection, OpenFlags, params_from_iter};
use serde::Serialize;
use serde_json::Value;

/// Rows returned when no limit is given.
pub const DEFAULT_LIMIT: usize = 50;
/// The most rows a query may return.
pub const MAX_LIMIT: usize = 1000;
/// A query is stopped after this long.
pub const TIME_LIMIT: Duration = Duration::from_secs(5);

/// The most bytes an answer may be as JSON, which is how it is sent: past it the query
/// fails with [`QueryError::TooLarge`] (issue 39: one statement could take all the
/// memory). Counted as JSON because a value can be six times its length there (a control
/// character is `\u0001`; security review, 2026-12-23).
pub const MAX_BYTES: usize = 8 * 1024 * 1024;
/// The longest text or blob SQLite may build while a query runs (SQLite's own limit is
/// 1,000,000,000 bytes): a statement past it fails with SQLite's "string or blob too
/// big". The limits above are on what comes back; this one is on what is made on the way
/// (`length(hex(zeroblob(200000000)))` made 400 MB and answered one number).
pub const MAX_BUILT_BYTES: i32 = 16 * 1024 * 1024;
/// One text value is cut to this many bytes.
pub const MAX_VALUE_BYTES: usize = 1024 * 1024;

/// What a user pane's statement is held to, on top of the limits above (second security
/// review, 5). A pane is someone else's code; `ccvista query` is the user's own and keeps
/// the limits above. The time limit is asked between the steps of SQLite's program:
/// one function call is one step and the calls of one row have no question between
/// them, so these bound how long a step is and how many a row has. Measured in a release
/// build on a loaded machine: over 1 MiB, a `LIKE` with a 100-byte pattern took 0.2 s
/// (with SQLite's 50,000 bytes, 78 s) and `hex`, `upper` or `json_quote` 1 ms. The
/// functions that take longer than in proportion are replaced ([`pane_functions`]).
///
/// The longest text or blob a pane's statement may build or READ: a stored value longer
/// than this fails the statement that reads it ("string or blob too big"), `substr` or
/// `length` of it too; the row's other columns are read.
pub const PANE_MAX_BUILT_BYTES: i32 = 1024 * 1024;
/// The longest `LIKE` or `GLOB` pattern in a pane's statement, in bytes: past it,
/// SQLite's "LIKE or GLOB pattern too complex".
pub const PANE_MAX_PATTERN_BYTES: i32 = 100;
/// The most `LIKE` and `GLOB` in one statement of a pane
/// ([`QueryError::TooManyPatterns`]): ten in one row are 2 s nothing interrupts.
pub const PANE_MAX_PATTERNS: usize = 10;
/// The most columns in a pane's answer, or in any list of its statement (SQLite's own
/// limit is 2,000): a row is held whole, every column at its full length, before any of
/// it is read, so an answer's row is at most this many times [`PANE_MAX_BUILT_BYTES`]
/// (64 MiB). What the calls of a row hold on the way is bounded by [`PANE_MAX_STEPS`]:
/// 131 MiB was the most measured.
pub const PANE_MAX_COLUMNS: i32 = 64;
/// The longest statement of a pane, in bytes, with the `SELECT * FROM (…) LIMIT n` around
/// it: how many calls one row can hold is bounded by how long the statement is.
pub const PANE_MAX_SQL_BYTES: i32 = 8 * 1024;
/// The most steps the program SQLite makes of a pane's statement may have (`EXPLAIN`
/// lists them; SQLite's own limit is 250,000,000): past it,
/// [`QueryError::TooComplex`]. SQLite asks when it makes room for more steps, which it
/// does by doubling, so what is taken in fact is 680 steps. A join of five tables with
/// every column is 160, a statement of three `WITH` parts and window functions 323; a
/// statement of 8 KiB of nothing but function calls is 2,900, and each call is time
/// nothing interrupts and a value held until the row is done.
pub const PANE_MAX_STEPS: i32 = 1000;
/// How deep an expression of a pane's statement nests, how many `SELECT` a compound one
/// joins, and how many arguments a function takes.
pub const PANE_MAX_DEPTH: i32 = 100;
/// See [`PANE_MAX_DEPTH`].
pub const PANE_MAX_COMPOUND: i32 = 100;
/// See [`PANE_MAX_DEPTH`].
pub const PANE_MAX_ARGUMENTS: i32 = 64;

/// A query's result.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Rows {
    /// The column names.
    pub columns: Vec<String>,
    /// The rows, each value as JSON.
    pub rows: Vec<Vec<Value>>,
}

/// Why a query was refused or failed.
#[derive(Debug)]
pub enum QueryError {
    /// The statement could change the database.
    NotReadOnly,
    /// It ran longer than [`TIME_LIMIT`].
    TooSlow,
    /// The answer holds more than [`MAX_BYTES`].
    TooLarge,
    /// A pane's statement holds more than [`PANE_MAX_PATTERNS`] `LIKE` and `GLOB`.
    TooManyPatterns,
    /// A pane's statement makes a program of more than [`PANE_MAX_STEPS`] steps.
    TooComplex,
    /// SQLite said no.
    Sql(rusqlite::Error),
}

impl std::fmt::Display for QueryError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotReadOnly => write!(
                f,
                "only read-only statements (SELECT, WITH ... SELECT) are allowed"
            ),
            Self::TooSlow => write!(
                f,
                "the query was stopped after {} seconds",
                TIME_LIMIT.as_secs()
            ),
            Self::TooLarge => write!(
                f,
                "the answer is larger than {} MB: ask for fewer rows or shorter values",
                MAX_BYTES / (1024 * 1024)
            ),
            Self::TooManyPatterns => write!(
                f,
                "a pane's statement may hold {PANE_MAX_PATTERNS} LIKE and GLOB at most"
            ),
            Self::TooComplex => write!(
                f,
                "the statement does too much for one statement of a pane: ask for fewer \
                 columns or calls in one statement"
            ),
            Self::Sql(e) => write!(f, "{e}"),
        }
    }
}

impl std::error::Error for QueryError {}

/// Open the database file read-only. One written by a newer CCVista is refused
/// ([`super::db::TooNew`]).
pub fn open_readonly(path: &Path) -> rusqlite::Result<Connection> {
    let flags = OpenFlags::SQLITE_OPEN_READ_ONLY
        | OpenFlags::SQLITE_OPEN_URI
        | OpenFlags::SQLITE_OPEN_NO_MUTEX;
    let conn = Connection::open_with_flags(path, flags)?;
    conn.busy_timeout(Duration::from_secs(5))?;
    // a newer CCVista's tables are not the ones `docs/SCHEMA.md` of this one describes
    super::db::refuse_newer(&conn)?;
    Ok(conn)
}

/// The first [`MAX_VALUE_BYTES`] of a text, less the bytes of a character the limit falls
/// inside: cut before it is copied.
fn cut(text: &[u8]) -> &[u8] {
    if text.len() <= MAX_VALUE_BYTES {
        return text;
    }
    let mut end = MAX_VALUE_BYTES;
    // a UTF-8 character is at most 4 bytes; its later bytes are 10xxxxxx
    while end > MAX_VALUE_BYTES - 3 && text[end] & 0xC0 == 0x80 {
        end -= 1;
    }
    &text[..end]
}

fn json(v: ValueRef) -> Value {
    match v {
        ValueRef::Null => Value::Null,
        ValueRef::Integer(i) => Value::from(i),
        ValueRef::Real(f) => Value::from(f),
        ValueRef::Text(t) => Value::String(String::from_utf8_lossy(cut(t)).into_owned()),
        ValueRef::Blob(b) => Value::String(format!("<{} bytes>", b.len())),
    }
}

/// A value's length as JSON, as `serde_json` writes it.
fn json_len(v: &Value) -> usize {
    match v {
        Value::String(s) => {
            let escapes: usize = s
                .bytes()
                .map(|b| match b {
                    b'"' | b'\\' | b'\n' | b'\r' | b'\t' | 0x08 | 0x0c => 1,
                    0..0x20 => 5,
                    _ => 0,
                })
                .sum();
            s.len() + escapes + 2
        }
        Value::Null => 4,
        other => other.to_string().len(),
    }
}

/// Run `sql` as `SELECT * FROM (<sql>) LIMIT n` with `params` bound in order. The
/// statement must be read-only; it is stopped after [`TIME_LIMIT`]; `limit` is capped
/// at [`MAX_LIMIT`]; a text is cut at [`MAX_VALUE_BYTES`], an answer past [`MAX_BYTES`]
/// is [`QueryError::TooLarge`], and no value longer than [`MAX_BUILT_BYTES`] is built
/// on the way. That last limit is the query's: the connection has its own back after.
pub fn query_readonly(
    conn: &mut Connection,
    sql: &str,
    params: &[String],
    limit: Option<usize>,
) -> Result<Rows, QueryError> {
    let before = conn
        .set_limit(Limit::SQLITE_LIMIT_LENGTH, MAX_BUILT_BYTES)
        .map_err(QueryError::Sql)?;
    let result = query_limited(conn, sql, params, limit, false);
    conn.set_limit(Limit::SQLITE_LIMIT_LENGTH, before)
        .map_err(QueryError::Sql)?;
    result
}

/// [`query_readonly`] for a user pane's statement, held to the `PANE_MAX_…` limits too,
/// with no database attached beside the one opened, and with `instr`, `replace`, `trim`,
/// `ltrim` and `rtrim` that take time in proportion to their arguments
/// ([`pane_functions`]). The limits and the functions stay on the connection: it is a
/// pane's from here on.
pub fn query_pane(
    conn: &mut Connection,
    sql: &str,
    params: &[String],
    limit: Option<usize>,
) -> Result<Rows, QueryError> {
    for (limit, most) in [
        (Limit::SQLITE_LIMIT_LENGTH, PANE_MAX_BUILT_BYTES),
        (
            Limit::SQLITE_LIMIT_LIKE_PATTERN_LENGTH,
            PANE_MAX_PATTERN_BYTES,
        ),
        (Limit::SQLITE_LIMIT_COLUMN, PANE_MAX_COLUMNS),
        (Limit::SQLITE_LIMIT_SQL_LENGTH, PANE_MAX_SQL_BYTES),
        (Limit::SQLITE_LIMIT_VDBE_OP, PANE_MAX_STEPS),
        (Limit::SQLITE_LIMIT_EXPR_DEPTH, PANE_MAX_DEPTH),
        (Limit::SQLITE_LIMIT_COMPOUND_SELECT, PANE_MAX_COMPOUND),
        (Limit::SQLITE_LIMIT_FUNCTION_ARG, PANE_MAX_ARGUMENTS),
        (Limit::SQLITE_LIMIT_ATTACHED, 0),
    ] {
        conn.set_limit(limit, most).map_err(QueryError::Sql)?;
    }
    pane_functions(conn).map_err(QueryError::Sql)?;
    match query_limited(conn, sql, params, limit, true) {
        // how SQLite says that a program would pass `SQLITE_LIMIT_VDBE_OP`
        Err(QueryError::Sql(e))
            if e.sqlite_error_code() == Some(rusqlite::ErrorCode::OutOfMemory) =>
        {
            Err(QueryError::TooComplex)
        }
        other => other,
    }
}

/// A function's argument as SQLite reads it for text: its bytes, and whether it is a
/// blob. `None` for NULL.
fn text_of<'a>(
    v: ValueRef<'a>,
    name: &str,
) -> rusqlite::Result<Option<(std::borrow::Cow<'a, [u8]>, bool)>> {
    Ok(match v {
        ValueRef::Null => None,
        ValueRef::Integer(i) => Some((i.to_string().into_bytes().into(), false)),
        // SQLite writes a real number its own way (`%!.15g`); none is written here
        ValueRef::Real(_) => {
            return Err(refused(
                name,
                "takes no real number in a pane's query: CAST it AS TEXT",
            ));
        }
        ValueRef::Text(t) => Some((t.into(), false)),
        ValueRef::Blob(b) => Some((b.into(), true)),
    })
}

fn refused(name: &str, why: &str) -> rusqlite::Error {
    rusqlite::Error::UserFunctionError(format!("{name} {why}").into())
}

/// The text of an argument, which must be UTF-8.
fn utf8<'a>(bytes: &'a [u8], name: &str) -> rusqlite::Result<&'a str> {
    std::str::from_utf8(bytes).map_err(|_| refused(name, "takes only UTF-8 text in a pane's query"))
}

/// The most byte comparisons `instr` makes over two blobs that are not UTF-8, where it
/// looks at every place: a few milliseconds.
const PANE_MAX_COMPARISONS: usize = 16 * 1024 * 1024;

/// SQLite's `instr(X, Y)`: where `Y` first is in `X`, counted from 1 in characters, or
/// in bytes when both are blobs; 0 when it is not there.
fn instr(x: ValueRef<'_>, y: ValueRef<'_>) -> rusqlite::Result<SqlValue> {
    let (Some((x, x_blob)), Some((y, y_blob))) = (text_of(x, "instr")?, text_of(y, "instr")?)
    else {
        return Ok(SqlValue::Null);
    };
    let at = match (std::str::from_utf8(&x), std::str::from_utf8(&y)) {
        // the standard library's search: time in proportion to the two lengths
        (Ok(x), Ok(y)) => x.find(y),
        // SQLite looks only where a character of `X` starts unless both are blobs, and
        // what a character is in bytes that are not UTF-8 is its own business
        _ if !(x_blob && y_blob) => {
            return Err(refused(
                "instr",
                "takes only UTF-8 text in a pane's query, or two blobs",
            ));
        }
        _ if y.is_empty() => Some(0),
        _ if y.len() > x.len() => None,
        _ if (x.len() - y.len() + 1).saturating_mul(y.len()) > PANE_MAX_COMPARISONS => {
            return Err(refused(
                "instr",
                "takes only blobs that are UTF-8 when they are this long, in a pane's query",
            ));
        }
        _ => x.windows(y.len()).position(|w| w == y),
    };
    let Some(at) = at else {
        return Ok(SqlValue::Integer(0));
    };
    let before = if x_blob && y_blob {
        at
    } else {
        // characters: every byte that does not continue one
        x[..at].iter().filter(|b| *b & 0xC0 != 0x80).count()
    };
    Ok(SqlValue::Integer(before as i64 + 1))
}

/// SQLite's `replace(X, Y, Z)`: `X` with every `Y` replaced by `Z`; `X` itself when `Y`
/// is empty. The answer's length is known before it is built, and one past
/// [`PANE_MAX_BUILT_BYTES`] is refused as SQLite refuses it.
fn replace(x: ValueRef<'_>, y: ValueRef<'_>, z: ValueRef<'_>) -> rusqlite::Result<SqlValue> {
    let (Some((x, _)), Some((y, _))) = (text_of(x, "replace")?, text_of(y, "replace")?) else {
        return Ok(SqlValue::Null);
    };
    let (x, y) = (utf8(&x, "replace")?, utf8(&y, "replace")?);
    // as SQLite: an empty `Y` answers `X` before `Z` is looked at, and to SQLite a `Y`
    // is empty when its first byte is zero
    if y.is_empty() || y.starts_with('\0') {
        return Ok(SqlValue::Text(x.to_string()));
    }
    let Some((z, _)) = text_of(z, "replace")? else {
        return Ok(SqlValue::Null);
    };
    let z = utf8(&z, "replace")?;
    let found = x.matches(y).count();
    let bytes = x.len() - found * y.len() + found.saturating_mul(z.len());
    if bytes > PANE_MAX_BUILT_BYTES as usize {
        return Err(rusqlite::Error::SqliteFailure(
            rusqlite::ffi::Error::new(rusqlite::ffi::SQLITE_TOOBIG),
            Some("string or blob too big".into()),
        ));
    }
    // built at its length: one allocation, not one at every doubling on the way
    let mut made = String::with_capacity(bytes);
    let mut parts = x.split(y);
    made.push_str(parts.next().unwrap_or_default());
    for part in parts {
        made.push_str(z);
        made.push_str(part);
    }
    Ok(SqlValue::Text(made))
}

/// SQLite's `trim`, `ltrim` and `rtrim`: `X` without the characters of `Y` (a space when
/// there is no `Y`) at its `left` end, its `right` end, or both.
fn trim(
    name: &str,
    x: ValueRef<'_>,
    y: Option<ValueRef<'_>>,
    left: bool,
    right: bool,
) -> rusqlite::Result<SqlValue> {
    let Some((x, _)) = text_of(x, name)? else {
        return Ok(SqlValue::Null);
    };
    // with a `Y`, one bit for every character there is (136 KiB): a character of `X` is
    // looked up, not compared with every one of `Y`, and a long `Y` is not sorted at
    // every call. Without one the set is a space, and nothing is made for it
    let mut set = Vec::new();
    if let Some(y) = y {
        let Some((y, _)) = text_of(y, name)? else {
            return Ok(SqlValue::Null);
        };
        set = vec![0u64; 0x11_0000 / 64];
        // as SQLite, which reads the set up to its first zero byte
        for c in utf8(&y, name)?.chars().take_while(|c| *c != '\0') {
            set[c as usize / 64] |= 1 << (c as usize % 64);
        }
    }
    let within = |c: char| match set.get(c as usize / 64) {
        Some(bits) => bits & (1 << (c as usize % 64)) != 0,
        None => c == ' ',
    };
    let mut text = utf8(&x, name)?;
    if left {
        text = text.trim_start_matches(within);
    }
    if right {
        text = text.trim_end_matches(within);
    }
    Ok(SqlValue::Text(text.to_string()))
}

/// On a pane's connection, SQLite's `instr`, `replace`, `trim`, `ltrim` and `rtrim` are
/// replaced by the ones above, which answer the same and take time in proportion to
/// their arguments. SQLite's own compare every place of one argument with all of the
/// other, inside one call that nothing interrupts (second security review, 5a; a
/// release build: `instr` over 1 MiB 21 s, `replace` 13 s, `trim` with a set over 128 KiB
/// 22 s). What these refuse and SQLite's take: a real number as an argument, and text
/// that is not UTF-8 (`instr` takes two blobs that are not, when they are short).
fn pane_functions(conn: &Connection) -> rusqlite::Result<()> {
    let flags = FunctionFlags::SQLITE_UTF8 | FunctionFlags::SQLITE_DETERMINISTIC;
    conn.create_scalar_function("instr", 2, flags, |ctx| {
        instr(ctx.get_raw(0), ctx.get_raw(1))
    })?;
    conn.create_scalar_function("replace", 3, flags, |ctx| {
        replace(ctx.get_raw(0), ctx.get_raw(1), ctx.get_raw(2))
    })?;
    for (name, left, right) in [
        ("trim", true, true),
        ("ltrim", true, false),
        ("rtrim", false, true),
    ] {
        conn.create_scalar_function(name, 1, flags, move |ctx| {
            trim(name, ctx.get_raw(0), None, left, right)
        })?;
        conn.create_scalar_function(name, 2, flags, move |ctx| {
            trim(name, ctx.get_raw(0), Some(ctx.get_raw(1)), left, right)
        })?;
    }
    Ok(())
}

fn query_limited(
    conn: &mut Connection,
    sql: &str,
    params: &[String],
    limit: Option<usize>,
    pane: bool,
) -> Result<Rows, QueryError> {
    let inner = sql.trim().trim_end_matches(';').trim();
    let limit = limit.unwrap_or(DEFAULT_LIMIT).min(MAX_LIMIT);
    // the statement as written must be read-only, not only the wrapper around it
    let readonly = conn.prepare(inner).map_err(QueryError::Sql)?.readonly();
    if !readonly {
        return Err(QueryError::NotReadOnly);
    }
    let wrapped = format!("SELECT * FROM ({inner}) LIMIT {limit}");
    let start = Instant::now();
    // asked at every loop of SQLite's program, not every 10,000 steps: a step can be a
    // function call over a megabyte, and 10,000 of those ran 7.7 s past a 1 s limit
    // (second security review, 5a). Nothing is asked inside one call or between the calls
    // of one row: the limits on a pane's statement bound those ([`query_pane`])
    conn.progress_handler(1, Some(move || start.elapsed() > TIME_LIMIT))
        .map_err(QueryError::Sql)?;
    // a pane's `LIKE` and `GLOB` are counted as the statement is compiled: SQLite asks
    // for each one written, in a subquery or a `WITH` too
    let over = Arc::new(AtomicBool::new(false));
    if pane {
        let (over, mut seen) = (over.clone(), 0);
        let count = move |ctx: AuthContext<'_>| {
            if let AuthAction::Function { function_name } = ctx.action
                && ["like", "glob"].contains(&function_name.to_ascii_lowercase().as_str())
            {
                seen += 1;
                if seen > PANE_MAX_PATTERNS {
                    over.store(true, Ordering::SeqCst);
                    return Authorization::Deny;
                }
            }
            Authorization::Allow
        };
        conn.authorizer(Some(count)).map_err(QueryError::Sql)?;
    }
    let result = run(conn, &wrapped, params);
    if pane {
        conn.authorizer(None::<fn(AuthContext<'_>) -> Authorization>)
            .map_err(QueryError::Sql)?;
    }
    conn.progress_handler(1, None::<fn() -> bool>)
        .map_err(QueryError::Sql)?;
    if over.load(Ordering::SeqCst) {
        return Err(QueryError::TooManyPatterns);
    }
    match result {
        Err(QueryError::Sql(e))
            if start.elapsed() > TIME_LIMIT
                && e.sqlite_error_code() == Some(rusqlite::ErrorCode::OperationInterrupted) =>
        {
            Err(QueryError::TooSlow)
        }
        other => other,
    }
}

/// One row's `n` values, each asked of `value` in turn, while the answer stays inside
/// [`MAX_BYTES`]: `bytes` counts the answer as it is sent (each value's JSON and its
/// comma, each row's brackets). At the first value past the limit, `None`: the values
/// after it are not asked for, so not copied (second security review, 5c: a row of 32
/// long values was copied whole before it was counted).
fn row_within(
    n: usize,
    bytes: &mut usize,
    mut value: impl FnMut(usize) -> Value,
) -> Option<Vec<Value>> {
    *bytes += 2;
    let mut values = Vec::with_capacity(n);
    for i in 0..n {
        let v = value(i);
        *bytes += json_len(&v) + 1;
        if *bytes > MAX_BYTES {
            return None;
        }
        values.push(v);
    }
    Some(values)
}

fn run(conn: &Connection, sql: &str, params: &[String]) -> Result<Rows, QueryError> {
    let mut stmt = conn.prepare(sql).map_err(QueryError::Sql)?;
    if !stmt.readonly() {
        return Err(QueryError::NotReadOnly);
    }
    let columns: Vec<String> = stmt.column_names().map(|c| c.to_string()).collect();
    let n = columns.len();
    let mut rows = Vec::new();
    let mut found = stmt
        .query(params_from_iter(params))
        .map_err(QueryError::Sql)?;
    let mut bytes = 0;
    while let Some(row) = found.next().map_err(QueryError::Sql)? {
        let values = row_within(n, &mut bytes, |i| {
            row.get_ref(i).map(json).unwrap_or(Value::Null)
        })
        .ok_or(QueryError::TooLarge)?;
        rows.push(values);
    }
    Ok(Rows { columns, rows })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_row_past_the_size_limit_is_not_copied_to_its_end() {
        // 32 values of 1 MiB: the ninth is the first past 8 MiB, and the last one asked
        let long = "0".repeat(MAX_VALUE_BYTES);
        let (mut asked, mut bytes) = (0, 0);
        let row = row_within(32, &mut bytes, |_| {
            asked += 1;
            Value::String(long.clone())
        });
        assert_eq!((row, asked), (None, 8));
        // a row inside the limit is whole, and counted as it is sent: `["00","00"]`
        let mut bytes = 0;
        let row = row_within(2, &mut bytes, |_| Value::String("00".into()));
        assert_eq!(row.map(|r| r.len()), Some(2));
        assert_eq!(bytes, 2 + 2 * 5);
    }
}
