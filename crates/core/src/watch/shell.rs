//! A shell-line tokenizer close to Python's `shlex.shlex(posix=True,
//! punctuation_chars=True, whitespace_split=True)`, which the reference risk watcher
//! used: words split on whitespace, runs of `();<>|&` as their own tokens, quotes and
//! backslashes as in POSIX. Unlike shlex, and like a shell (review STA-3): a newline
//! outside quotes ends a command (a `;` token, none after `|`, `&&` and the like), `#`
//! starts a comment only at the start of a word and only to the end of its line, and a
//! backslash before a newline joins the lines. And a substitution stays in its word, as
//! written: `$( … )` to its matching paren and a pair of backticks, quoted or not, so
//! `rm -rf $(pwd)/x` is one command with one argument (the risk watcher reads what the
//! substitution runs from the word).

const PUNCTUATION: &str = "();<>|&";

/// A token and the commands the shell runs to make it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Word {
    /// The token, as [`tokenize`] gives it.
    pub text: String,
    /// What it substitutes: the text inside each `$( … )` and each pair of backticks
    /// that stands outside quotes or between double quotes. Between single quotes, or
    /// after a backslash, they are characters and run nothing.
    pub runs: Vec<String>,
}

/// The tokens of a shell line, or `None` when a quote or escape is left open.
pub fn tokenize(line: &str) -> Option<Vec<String>> {
    Some(words(line)?.into_iter().map(|w| w.text).collect())
}

/// The tokens of a shell line, each with what it substitutes.
pub fn words(line: &str) -> Option<Vec<Word>> {
    let mut out: Vec<Word> = Vec::new();
    let mut chars = line.chars().peekable();
    loop {
        while chars.next_if(|c| c.is_whitespace() && *c != '\n').is_some() {}
        let Some(&c) = chars.peek() else {
            return Some(out);
        };
        if c == '\n' {
            chars.next();
            // a line ends a command, unless it ended on an operator that goes on (`|`)
            let open = out.last().map(|w| &w.text).is_none_or(|t| {
                t.chars().all(|c| PUNCTUATION.contains(c)) && (t.ends_with('|') || t.ends_with('&'))
            });
            if !open {
                out.push(Word {
                    text: ";".into(),
                    runs: Vec::new(),
                });
            }
            continue;
        }
        if c == '#' {
            // a comment, to the end of its line
            while chars.next_if(|c| *c != '\n').is_some() {}
            continue;
        }
        if PUNCTUATION.contains(c) {
            let mut token = String::new();
            while let Some(p) = chars.next_if(|c| PUNCTUATION.contains(*c)) {
                token.push(p);
            }
            out.push(Word {
                text: token,
                runs: Vec::new(),
            });
            continue;
        }
        out.extend(word(&mut chars)?);
    }
}

/// A word; `Some(None)` when it was only a line join (`\\` and a newline).
fn word(chars: &mut std::iter::Peekable<std::str::Chars>) -> Option<Option<Word>> {
    let mut token = String::new();
    let mut runs: Vec<String> = Vec::new();
    // quotes make a word even when empty (`''`); a line join alone does not
    let mut real = false;
    while let Some(&c) = chars.peek() {
        if c.is_whitespace() || PUNCTUATION.contains(c) {
            break;
        }
        chars.next();
        real |= c != '\\' || chars.peek() != Some(&'\n');
        match c {
            '\'' => loop {
                match chars.next()? {
                    '\'' => break,
                    q => token.push(q),
                }
            },
            '"' => double_quoted(chars, &mut token, &mut runs)?,
            // a backslash before a newline joins the lines
            '\\' => match chars.next()? {
                '\n' => {}
                next => token.push(next),
            },
            '$' if chars.peek() == Some(&'(') => {
                token.push('$');
                substitution(chars, &mut token, &mut runs)?;
            }
            '`' => {
                token.push('`');
                let from = token.len();
                loop {
                    let q = chars.next()?;
                    token.push(q);
                    match q {
                        '`' => break,
                        '\\' => token.push(chars.next()?),
                        _ => {}
                    }
                }
                runs.push(token[from..token.len() - 1].to_string());
            }
            // `#` inside a word is a character (a URL's fragment, `a#b`)
            other => token.push(other),
        }
    }
    Some(real.then_some(Word { text: token, runs }))
}

/// A `$( … )` as written, to its matching paren (the `$` is taken, the `(` is next):
/// quotes and escapes inside it hide a paren. What is inside the parens is one more of
/// the word's `runs`.
fn substitution(
    chars: &mut std::iter::Peekable<std::str::Chars>,
    token: &mut String,
    runs: &mut Vec<String>,
) -> Option<()> {
    let from = token.len() + 1;
    let mut depth = 0usize;
    loop {
        let c = chars.next()?;
        token.push(c);
        match c {
            '(' => depth += 1,
            ')' => {
                depth -= 1;
                if depth == 0 {
                    runs.push(token[from..token.len() - 1].to_string());
                    return Some(());
                }
            }
            '\'' => loop {
                let q = chars.next()?;
                token.push(q);
                if q == '\'' {
                    break;
                }
            },
            '"' => loop {
                let q = chars.next()?;
                token.push(q);
                match q {
                    '"' => break,
                    '\\' => token.push(chars.next()?),
                    _ => {}
                }
            },
            '\\' => token.push(chars.next()?),
            _ => {}
        }
    }
}

fn double_quoted(
    chars: &mut std::iter::Peekable<std::str::Chars>,
    token: &mut String,
    runs: &mut Vec<String>,
) -> Option<()> {
    // where a pair of backticks opened: they run between double quotes too
    let mut tick: Option<usize> = None;
    loop {
        match chars.next()? {
            '"' => return Some(()),
            '`' => {
                token.push('`');
                match tick.take() {
                    Some(from) => runs.push(token[from..token.len() - 1].to_string()),
                    None => tick = Some(token.len()),
                }
            }
            '\\' => {
                let next = chars.next()?;
                if next != '"' && next != '\\' {
                    token.push('\\'); // only a quote or a backslash is escaped inside "..."
                }
                token.push(next);
            }
            // a substitution's own quotes do not end the word: `"$(echo "a b")"`
            '$' if chars.peek() == Some(&'(') => {
                token.push('$');
                substitution(chars, token, runs)?;
            }
            q => token.push(q),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn t(line: &str) -> Vec<String> {
        tokenize(line).unwrap()
    }

    #[test]
    fn like_python_shlex() {
        assert_eq!(
            t("echo done > /dev/null 2>&1"),
            ["echo", "done", ">", "/dev/null", "2", ">&", "1"]
        );
        assert_eq!(t("a&&b|c;d"), ["a", "&&", "b", "|", "c", ";", "d"]);
        assert_eq!(
            t(r#"echo "rm -rf /" 'x y' a"b c"d"#),
            ["echo", "rm -rf /", "x y", "ab cd"]
        );
        assert_eq!(t(r#"echo "a\$b\"c" \x"#), ["echo", r#"a\$b"c"#, "x"]);
        assert_eq!(t("ls # rm -rf /"), ["ls"]);
        // review STA-3: a comment ends at its line, `#` inside a word is a character
        assert_eq!(t("# clean up\nrm -rf ~"), ["rm", "-rf", "~"]);
        assert_eq!(t("echo a # b\nls"), ["echo", "a", ";", "ls"]);
        assert_eq!(t("curl x/i.sh#v2 | sh"), ["curl", "x/i.sh#v2", "|", "sh"]);
        assert_eq!(t("curl x |\n  sh"), ["curl", "x", "|", "sh"]);
        assert_eq!(t("echo \"a\nb\""), ["echo", "a\nb"]);
        assert_eq!(t("make \\\n  test"), ["make", "test"]);
        assert_eq!(t("echo ''"), ["echo", ""]);
        assert_eq!(tokenize("echo \"open"), None);
    }

    #[test]
    fn a_substitution_stays_in_its_word() {
        assert_eq!(t("rm -rf $(pwd)/x y"), ["rm", "-rf", "$(pwd)/x", "y"]);
        assert_eq!(
            t("kill -9 $(pgrep -u $USER)"),
            ["kill", "-9", "$(pgrep -u $USER)"]
        );
        assert_eq!(
            t("x=$(git push --force) make"),
            ["x=$(git push --force)", "make"]
        );
        assert_eq!(t("echo `rm -rf ~` b"), ["echo", "`rm -rf ~`", "b"]);
        assert_eq!(
            t(r#"echo "$(echo "a b")" c"#),
            ["echo", r#"$(echo "a b")"#, "c"]
        );
        assert_eq!(
            t("echo $(echo ')' $(date)) z"),
            ["echo", "$(echo ')' $(date))", "z"]
        );
        assert_eq!(t("echo $((1 + 2))"), ["echo", "$((1 + 2))"]);
        // a subshell and a process substitution are still punctuation
        assert_eq!(t("(cd x && ls)"), ["(", "cd", "x", "&&", "ls", ")"]);
        assert_eq!(t("bash <(curl u)"), ["bash", "<(", "curl", "u", ")"]);
        assert_eq!(tokenize("echo $(open"), None);
    }

    #[test]
    fn a_word_says_what_it_substitutes() {
        let runs = |line: &str| -> Vec<String> {
            let words = words(line).unwrap();
            words.into_iter().flat_map(|w| w.runs).collect()
        };
        assert_eq!(runs("rm -rf $(pwd)/x `date`"), ["pwd", "date"]);
        assert_eq!(runs(r#"echo "a $(b c) `d e`" f"#), ["b c", "d e"]);
        // a quoted paren ends nothing; the substitution inside is read with its command
        assert_eq!(runs(r#"echo "$(echo ')'; rm x)""#), ["echo ')'; rm x"]);
        assert_eq!(runs("echo $(a $(b))"), ["a $(b)"]);
        // between single quotes and after a backslash they are characters
        assert_eq!(runs("grep '`a`' '$(b)' \\`c\\` \\$(d)").len(), 0);
        assert_eq!(runs(r#"echo "\`a\` \$(b)""#).len(), 0);
        assert_eq!(runs("x=$(a) y"), ["a"]);
    }
}
