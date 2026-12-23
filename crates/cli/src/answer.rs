//! The answer to a `[y/N]` question, the same for every command that asks one (`init`,
//! `import-ccview`, `config import`, `panes install`).

/// Whether a typed line says yes: `y`, `Y` or `yes`, spaces around it ignored. Anything
/// else, an empty line and the end of the input included, is no.
pub fn is_yes(line: &str) -> bool {
    matches!(line.trim(), "y" | "Y" | "yes")
}

#[cfg(test)]
mod tests {
    use super::is_yes;

    #[test]
    fn y_and_yes_are_yes_and_everything_else_is_no() {
        for yes in ["y", "Y", "yes", "y\n", " yes \r\n"] {
            assert!(is_yes(yes), "{yes:?}");
        }
        for no in [
            "", "\n", "n", "N", "no", "Yes", "YES", "yy", "yes!", "y es", "ok", "si",
        ] {
            assert!(!is_yes(no), "{no:?}");
        }
    }
}
