//! A lone surrogate escape in a log line (`"\ud83d"` without its `\udeXX`, an emoji cut
//! in half): serde_json refuses the whole line for it, and the message or tool result
//! would be missing from every pane. The half is replaced by `\ufffd` and the line is
//! read again.

/// The UTF-16 unit of the `\uXXXX` escape that starts at `at`, if one starts there.
fn unit(line: &[u8], at: usize) -> Option<u16> {
    let escape = line.get(at..at + 6)?;
    let hex = &escape[2..];
    if &escape[..2] != b"\\u" || !hex.iter().all(u8::is_ascii_hexdigit) {
        return None;
    }
    u16::from_str_radix(std::str::from_utf8(hex).ok()?, 16).ok()
}

/// The line with each lone surrogate escape replaced by `\ufffd`: a high one
/// (`\uD800`–`\uDBFF`) not followed at once by a low one (`\uDC00`–`\uDFFF`), or a low
/// one not preceded by a high one. `None` when there is none. A backslash takes the
/// character after it with it, so the `ud83d` of `\\ud83d` is text.
pub(super) fn without_lone(line: &[u8]) -> Option<Vec<u8>> {
    let mut out: Option<Vec<u8>> = None;
    let mut at = 0;
    while at < line.len() {
        if line[at] != b'\\' {
            at += 1;
            continue;
        }
        let Some(first) = unit(line, at) else {
            at += 2;
            continue;
        };
        let low = |u: u16| (0xDC00..=0xDFFF).contains(&u);
        let paired = (0xD800..=0xDBFF).contains(&first) && unit(line, at + 6).is_some_and(low);
        if paired {
            at += 12;
            continue;
        }
        if (0xD800..=0xDFFF).contains(&first) {
            out.get_or_insert_with(|| line.to_vec())[at..at + 6].copy_from_slice(b"\\ufffd");
        }
        at += 6;
    }
    out
}
