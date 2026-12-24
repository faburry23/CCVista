//! Follow an append-only file from a byte offset, returning complete raw lines.

use std::collections::VecDeque;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::time::Instant;

/// The most bytes one `poll` reads, so a huge log is replayed in steps.
pub const CHUNK: usize = 4 * 1024 * 1024;

/// Reads new complete lines from a file as it grows.
///
/// `poll()` returns complete lines as raw bytes, trailing newline included, so the
/// caller can mirror them byte for byte. A trailing partial line waits for its
/// newline. `offset` is always just after the last complete line returned.
#[derive(Debug)]
pub struct Tailer {
    path: PathBuf,
    /// Just after the last complete line returned.
    pub offset: u64,
    /// Set by the last `poll` when the file was truncated or replaced.
    pub reset: bool,
    /// Set by the last `poll` when it stopped at the chunk size with data left.
    pub more: bool,
    chunk: usize,
    buf: Vec<u8>,
    file_id: Option<u64>,
    pace: Option<Pace>,
}

/// An archived log played back at its own pace times `speed` (PLAN 3.6, replay).
///
/// Only where each line is and when it happened is kept; a line is read from the file
/// when it is due (review.md B.6: a 220 MB archive is not held in memory).
#[derive(Debug)]
struct Pace {
    /// Lines not yet given out.
    lines: VecDeque<PacedLine>,
    /// The archive, kept open while lines remain.
    file: Option<File>,
    /// When the clock was last set: the log time then was `from_ms`.
    started: Instant,
    /// The log time (ms since the first line's) at `started` (owner's note 15: a speed
    /// change or a seek sets the clock again from where the replay is).
    from_ms: f64,
    speed: f64,
    /// Since when it is paused (the replay's space key).
    paused_at: Option<Instant>,
    /// The time of the last line given out.
    last_ms: i64,
    /// Every line due at once, one per poll, paused or not: a seek (owner's note 15).
    rush: bool,
}

/// One line of a paced replay: its time (ms since the first line's), where it starts in
/// the file and its length (newline included).
#[derive(Debug, Clone, Copy)]
struct PacedLine {
    ms: i64,
    at: u64,
    len: u32,
}

/// The log time of a raw line (its `timestamp`), when it has one. A cheap scan for the
/// key rather than a JSON parse: the adapter parses the line once, later. Only the line's
/// own key counts, the one in its outermost object: a `"timestamp"` nested deeper (a
/// tool's input, a snapshot) is another thing's time (issue 38). Strings are stepped
/// over whole, so a brace or a quote inside one changes nothing.
fn line_ms(line: &[u8]) -> Option<i64> {
    const KEY: &[u8] = b"timestamp";
    let mut depth = 0usize;
    let mut i = 0;
    while i < line.len() {
        match line[i] {
            b'{' | b'[' => depth += 1,
            b'}' | b']' => depth = depth.saturating_sub(1),
            b'"' => {
                let start = i + 1;
                let mut end = start;
                while end < line.len() && line[end] != b'"' {
                    end += if line[end] == b'\\' { 2 } else { 1 };
                }
                if depth == 1
                    && line.get(start..end) == Some(KEY)
                    && let Some(ms) = time_after_key(line.get(end + 1..)?)
                {
                    return Some(ms);
                }
                i = end;
            }
            _ => {}
        }
        i += 1;
    }
    None
}

/// The time in what follows a `"timestamp"` key: a colon, then a string.
fn time_after_key(rest: &[u8]) -> Option<i64> {
    let rest = &rest[rest.iter().position(|b| !b.is_ascii_whitespace())?..];
    let rest = rest.strip_prefix(b":")?;
    let rest = &rest[rest.iter().position(|b| !b.is_ascii_whitespace())?..];
    let rest = rest.strip_prefix(b"\"")?;
    let end = rest.iter().position(|b| *b == b'"')?;
    crate::adapter::claude::time::parse_ms(std::str::from_utf8(&rest[..end]).ok()?)
}

/// Where each complete line of `path` is and when it happened.
fn index_lines(path: &Path) -> (Option<File>, VecDeque<PacedLine>) {
    use std::io::BufRead;
    let Ok(file) = File::open(path) else {
        return (None, VecDeque::new());
    };
    let mut reader = std::io::BufReader::with_capacity(1 << 20, &file);
    let mut lines = VecDeque::new();
    let (mut first, mut last, mut at) = (None::<i64>, 0, 0u64);
    let mut line = Vec::new();
    loop {
        line.clear();
        let Ok(n) = reader.read_until(b'\n', &mut line) else {
            break;
        };
        if n == 0 || !line.ends_with(b"\n") {
            break;
        }
        if let Some(ms) = line_ms(&line) {
            let start = *first.get_or_insert(ms);
            last = last.max(ms - start);
        }
        let len = u32::try_from(n).unwrap_or(u32::MAX);
        lines.push_back(PacedLine { ms: last, at, len });
        at += n as u64;
    }
    drop(reader);
    (Some(file), lines)
}

impl Tailer {
    /// A tailer that starts at `offset`.
    pub fn new(path: &Path, offset: u64) -> Self {
        Self::with_chunk(path, offset, CHUNK)
    }

    /// A tailer that reads at most `chunk` bytes per poll.
    pub fn with_chunk(path: &Path, offset: u64, chunk: usize) -> Self {
        Self {
            path: path.to_path_buf(),
            offset,
            reset: false,
            more: false,
            chunk: chunk.max(1),
            buf: Vec::new(),
            file_id: None,
            pace: None,
        }
    }

    /// A tailer that gives out a finished log's lines as they happened, `speed` times
    /// faster (0 = all at once). A line without a time goes out with the one before.
    pub fn paced(path: &Path, speed: f64) -> Self {
        let mut t = Self::new(path, 0);
        let (file, lines) = index_lines(path);
        t.pace = Some(Pace {
            lines,
            file,
            started: Instant::now(),
            from_ms: 0.0,
            speed,
            paused_at: None,
            last_ms: 0,
            rush: false,
        });
        t
    }

    /// Pause or resume a paced replay; the time spent paused does not count. No effect on
    /// a live tailer.
    pub fn set_paused(&mut self, paused: bool) {
        if let Some(pace) = self.pace.as_mut() {
            pace.set_paused(paused, Instant::now());
        }
    }

    /// A paced replay's speed from now on, from where it is (owner's note 15).
    pub fn set_speed(&mut self, speed: f64) {
        if let Some(pace) = self.pace.as_mut() {
            pace.set_speed(speed, Instant::now());
        }
    }

    /// Give out a paced replay's lines at once, one per poll, paused or not, until
    /// [`Tailer::settle`]: a seek (owner's note 15).
    pub fn rush(&mut self) {
        if let Some(pace) = self.pace.as_mut() {
            pace.rush = true;
        }
    }

    /// End a rush: the lines after it are due at their own time from the last one given.
    pub fn settle(&mut self) {
        if let Some(pace) = self.pace.as_mut() {
            pace.settle(Instant::now());
        }
    }

    /// For a paced replay: the bytes it keeps per line not yet given out (review.md B.6).
    pub fn paced_resident_bytes(&self) -> Option<usize> {
        self.pace
            .as_ref()
            .map(|p| p.lines.len() * std::mem::size_of::<PacedLine>())
    }

    /// For a paced replay: (paused, every line given out). None for a live tailer.
    pub fn replay_state(&self) -> Option<(bool, bool)> {
        self.pace
            .as_ref()
            .map(|p| (p.paused_at.is_some(), p.lines.is_empty()))
    }

    /// The file being followed.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// The new complete lines since the last poll.
    pub fn poll(&mut self) -> Vec<Vec<u8>> {
        if let Some(pace) = self.pace.as_mut() {
            let (lines, more) = pace.due(Instant::now(), &mut self.offset, self.chunk);
            self.more = more;
            return lines;
        }
        self.reset = false;
        let Ok(meta) = std::fs::metadata(&self.path) else {
            // gone or unreadable: nothing more until it is back (a caller that reads while
            // `more` is set would never stop otherwise)
            self.more = false;
            return Vec::new();
        };
        let id = file_id(&self.path, &meta);
        if self.file_id.is_some() && id != self.file_id {
            self.restart();
        }
        self.file_id = id;
        if meta.len() < self.read_pos() {
            self.restart();
        }
        let read_pos = self.read_pos();
        if meta.len() == read_pos {
            self.more = false;
            return Vec::new();
        }
        let Ok(data) = self.read_at(read_pos) else {
            self.more = false;
            return Vec::new();
        };
        self.more = more_after(read_pos, data.len(), meta.len());
        self.buf.extend_from_slice(&data);
        self.take_lines()
    }

    fn read_pos(&self) -> u64 {
        self.offset + self.buf.len() as u64
    }

    fn read_at(&self, pos: u64) -> std::io::Result<Vec<u8>> {
        let mut file = File::open(&self.path)?;
        file.seek(SeekFrom::Start(pos))?;
        let mut data = Vec::new();
        file.take(self.chunk as u64).read_to_end(&mut data)?;
        Ok(data)
    }

    fn take_lines(&mut self) -> Vec<Vec<u8>> {
        let Some(last_newline) = self.buf.iter().rposition(|b| *b == b'\n') else {
            return Vec::new();
        };
        let rest = self.buf.split_off(last_newline + 1);
        let complete = std::mem::replace(&mut self.buf, rest);
        self.offset += complete.len() as u64;
        complete
            .split_inclusive(|b| *b == b'\n')
            .map(<[u8]>::to_vec)
            .collect()
    }

    fn restart(&mut self) {
        self.offset = 0;
        self.buf.clear();
        self.reset = true;
    }
}

impl Pace {
    /// The log time reached at `now`: the clock stands still while paused.
    fn elapsed(&self, now: Instant) -> f64 {
        let at = self.paused_at.unwrap_or(now);
        self.from_ms
            + at.saturating_duration_since(self.started).as_secs_f64() * 1000.0 * self.speed
    }

    fn set_paused(&mut self, paused: bool, now: Instant) {
        match (paused, self.paused_at) {
            (true, None) => self.paused_at = Some(now),
            (false, Some(at)) => {
                self.started += now.saturating_duration_since(at);
                self.paused_at = None;
            }
            _ => {}
        }
    }

    /// The clock set again from the log time reached, at the new speed; at full speed the
    /// clock stands still while the lines go out, so the last line given is the time
    /// reached then.
    fn set_speed(&mut self, speed: f64, now: Instant) {
        self.from_ms = self.elapsed(now).max(self.last_ms as f64);
        self.started = self.paused_at.unwrap_or(now);
        self.speed = speed;
    }

    /// The rush ends; the clock goes on from the last line given out.
    fn settle(&mut self, now: Instant) {
        self.rush = false;
        self.from_ms = self.last_ms as f64;
        self.started = self.paused_at.unwrap_or(now);
    }

    /// The lines whose time has come, at most about `chunk` bytes of them (in a rush, the
    /// next line, whatever its time); and whether more are due already.
    fn due(&mut self, now: Instant, offset: &mut u64, chunk: usize) -> (Vec<Vec<u8>>, bool) {
        if self.rush {
            let Some(line) = self.lines.pop_front() else {
                self.file = None;
                return (Vec::new(), false);
            };
            *offset += u64::from(line.len);
            self.last_ms = line.ms;
            let out: Vec<Vec<u8>> = self.read(line).into_iter().collect();
            if self.lines.is_empty() {
                self.file = None;
            }
            return (out, !self.lines.is_empty());
        }
        if self.paused_at.is_some() {
            return (Vec::new(), false);
        }
        let now = self.elapsed(now);
        let speed = self.speed;
        let is_due = move |l: &PacedLine| speed <= 0.0 || (l.ms as f64) <= now;
        let mut out = Vec::new();
        let mut read = 0usize;
        while let Some(line) = self.lines.front().copied() {
            if !is_due(&line) || (read > 0 && read + line.len as usize > chunk) {
                break;
            }
            self.lines.pop_front();
            *offset += u64::from(line.len);
            self.last_ms = line.ms;
            read += line.len as usize;
            if let Some(bytes) = self.read(line) {
                out.push(bytes);
            }
        }
        if self.lines.is_empty() {
            self.file = None;
        }
        let more = self.lines.front().is_some_and(is_due);
        (out, more)
    }

    /// One line's bytes from the archive.
    fn read(&mut self, line: PacedLine) -> Option<Vec<u8>> {
        let file = self.file.as_mut()?;
        let mut bytes = vec![0; line.len as usize];
        file.seek(SeekFrom::Start(line.at)).ok()?;
        file.read_exact(&mut bytes).ok()?;
        Some(bytes)
    }
}

/// What tells a replaced file from the same file: the inode on Unix, the file index on
/// Windows (its creation time does not: NTFS gives a file made under a just-removed name
/// the old one's for 15 s). Elsewhere there is none, and only a shrinking file is noticed.
#[cfg(unix)]
fn file_id(_path: &Path, meta: &std::fs::Metadata) -> Option<u64> {
    use std::os::unix::fs::MetadataExt;
    Some(meta.ino())
}

/// Opened only to ask: `File::open` on Windows shares reading, writing and deleting, so
/// Claude Code's writes and renames go on.
#[cfg(windows)]
fn file_id(path: &Path, _meta: &std::fs::Metadata) -> Option<u64> {
    let file = File::open(path).ok()?;
    winapi_util::file::information(&file)
        .ok()
        .map(|i| i.file_index())
}

#[cfg(not(any(unix, windows)))]
fn file_id(_path: &Path, _meta: &std::fs::Metadata) -> Option<u64> {
    None
}

/// The offset just after the last complete line (to start at the end, `history: tail`).
pub fn end_offset(path: &Path) -> u64 {
    let Ok(mut file) = File::open(path) else {
        return 0;
    };
    let Ok(size) = file.seek(SeekFrom::End(0)) else {
        return 0;
    };
    let back = size.min(1 << 20);
    let mut tail = Vec::new();
    if file.seek(SeekFrom::Start(size - back)).is_err() || file.read_to_end(&mut tail).is_err() {
        return 0;
    }
    match tail.iter().rposition(|b| *b == b'\n') {
        Some(i) => size - back + i as u64 + 1,
        None => size - back,
    }
}

/// Whether a read of `got` bytes at `read_pos` left more of a file of `len` bytes. A
/// read of nothing never does, whatever the size says (review FOL-6).
fn more_after(read_pos: u64, got: usize, len: u64) -> bool {
    got > 0 && read_pos + (got as u64) < len
}

#[cfg(test)]
mod more_tests {
    use super::more_after;

    #[test]
    fn a_read_of_nothing_is_never_more() {
        // review FOL-6: a file system whose size runs ahead of its data (a network or FUSE
        // mount) returns 0 bytes while the size says more; `more` kept read_lines looping
        // with nothing read, under the hub lock
        assert!(!more_after(100, 0, 500), "0 bytes read, more set");
        assert!(more_after(100, 50, 500));
        assert!(!more_after(100, 400, 500));
    }
}

#[cfg(test)]
mod pace_tests {
    // owner's note 15: the replay's speed changes, its rush and its settling, at fixed
    // instants (a test never reads the clock)
    use std::time::Duration;

    use super::*;

    /// A replay of lines at these times (ms), one byte each, with no file behind them.
    fn pace(ms: &[i64], speed: f64, t0: Instant) -> Pace {
        Pace {
            lines: ms
                .iter()
                .map(|&ms| PacedLine { ms, at: 0, len: 1 })
                .collect(),
            file: None,
            started: t0,
            from_ms: 0.0,
            speed,
            paused_at: None,
            last_ms: 0,
            rush: false,
        }
    }

    /// How many lines are given out at `now`.
    fn take(p: &mut Pace, now: Instant) -> u64 {
        let mut offset = 0;
        p.due(now, &mut offset, 1 << 20);
        offset
    }

    fn ms(n: u64) -> Duration {
        Duration::from_millis(n)
    }

    #[test]
    fn a_speed_change_keeps_the_time_reached() {
        let t0 = Instant::now();
        let mut p = pace(&[0, 1000, 2000, 3000, 13_000], 1.0, t0);
        assert_eq!(take(&mut p, t0 + ms(1500)), 2);
        // 10×: 500 ms of log time left to the next line is 50 ms now
        p.set_speed(10.0, t0 + ms(1500));
        assert_eq!(take(&mut p, t0 + ms(1540)), 0);
        assert_eq!(take(&mut p, t0 + ms(1560)), 1);
        // back to 1×: at 2100 ms of log time, the next line is 900 ms away
        p.set_speed(1.0, t0 + ms(1560));
        assert_eq!(take(&mut p, t0 + ms(2459)), 0);
        assert_eq!(take(&mut p, t0 + ms(2461)), 1);
        // paused at 3001 ms, 10× while paused, 5 s later resumed: 9999 ms of log time
        // left is 1 s
        p.set_paused(true, t0 + ms(2462));
        p.set_speed(10.0, t0 + ms(4000));
        p.set_paused(false, t0 + ms(7462));
        assert_eq!(take(&mut p, t0 + ms(8461)), 0);
        assert_eq!(take(&mut p, t0 + ms(8463)), 1);
    }

    #[test]
    fn from_full_speed_a_speed_goes_on_from_the_last_line_given() {
        // at speed 0 the clock stands still while every line goes out: 1x after it goes on
        // from the last line, not from where full speed began
        let t0 = Instant::now();
        let mut p = pace(&[0, 100, 200, 60_000], 0.0, t0);
        let mut offset = 0;
        p.due(t0, &mut offset, 3);
        assert_eq!(offset, 3);
        p.set_speed(1.0, t0);
        assert_eq!(take(&mut p, t0 + ms(59_799)), 0);
        assert_eq!(take(&mut p, t0 + ms(59_801)), 1);
    }

    #[test]
    fn a_rush_gives_one_line_per_poll_whatever_the_time_paused_or_not() {
        let t0 = Instant::now();
        let mut p = pace(&[0, 60_000, 120_000, 180_000], 1.0, t0);
        p.set_paused(true, t0);
        assert_eq!(take(&mut p, t0), 0, "paused");
        p.rush = true;
        for left in [3, 2, 1, 0] {
            let mut offset = 0;
            let (_, more) = p.due(t0, &mut offset, 1 << 20);
            assert_eq!((offset, p.lines.len(), more), (1, left, left > 0));
        }
    }

    #[test]
    fn settling_starts_the_clock_at_the_last_line_given() {
        let t0 = Instant::now();
        let mut p = pace(&[0, 100, 200, 1200], 1.0, t0);
        p.rush = true;
        for _ in 0..3 {
            assert_eq!(take(&mut p, t0), 1);
        }
        p.settle(t0);
        assert!(!p.rush);
        assert_eq!(take(&mut p, t0 + ms(999)), 0);
        assert_eq!(take(&mut p, t0 + ms(1001)), 1);
    }
}

#[cfg(test)]
mod line_time_tests {
    use super::*;

    const NESTED: &str = r#"{"type":"assistant","message":{"content":[{"type":"tool_use","name":"Write","input":{"timestamp":"2099-01-01T00:00:00.000Z","text":"a } and a \" in it"}}]},"timestamp":"2026-11-24T10:00:01.000Z"}"#;

    #[test]
    fn a_line_s_time_is_its_own_timestamp_not_one_nested_in_it() {
        // issue 38: the first `"timestamp"` text counted, also one inside a tool's input
        let own = line_ms(br#"{"timestamp":"2026-11-24T10:00:01.000Z"}"#);
        assert!(own.is_some());
        assert_eq!(line_ms(NESTED.as_bytes()), own);
        // no time of its own: none, whatever is nested (a file-history-snapshot)
        let snapshot = br#"{"type":"file-history-snapshot","snapshot":{"timestamp":"2099-01-01T00:00:00.000Z"}}"#;
        assert_eq!(line_ms(snapshot), None);
        // spaces around the colon, as before
        let spaced = br#"{"type": "user", "timestamp" : "2026-11-24T10:00:01.000Z"}"#;
        assert_eq!(line_ms(spaced), own);
    }

    #[test]
    fn a_replay_does_not_wait_for_a_nested_time_far_ahead() {
        // issue 38: the lines after one with a nested 2099 were due in 2099
        let dir = std::env::temp_dir().join(format!("ccvista-nested-time-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("log.jsonl");
        let first = r#"{"type":"user","timestamp":"2026-11-24T10:00:00.000Z"}"#;
        let last = r#"{"type":"user","timestamp":"2026-11-24T10:00:02.000Z"}"#;
        std::fs::write(&path, format!("{first}\n{NESTED}\n{last}\n")).unwrap();
        let (_, lines) = index_lines(&path);
        let _ = std::fs::remove_dir_all(&dir);
        let ms: Vec<i64> = lines.iter().map(|l| l.ms).collect();
        assert_eq!(ms, [0, 1000, 2000]);
    }
}
