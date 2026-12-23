//! The risk rules as tables: what must be flagged (with its rule and level), what must
//! not be, and a printed list that asserts nothing (the commands a reviewer called
//! dangerous that are left unflagged on purpose, and the harmless ones still marked).
//! The commands are text: nothing here runs one.

use ccboard_core::model::FindingLevel::{self, Caution, Danger};
use ccboard_core::watch::risk::classify;

const PROJECT: &str = "/Users/me/proj";

/// Every row that differs, not only the first.
fn flagged(rows: &[(&str, &str, FindingLevel)]) {
    let wrong: Vec<String> = rows
        .iter()
        .filter_map(|(command, rule, level)| {
            let got = classify(command, Some(PROJECT)).map(|r| (r.rule, r.level));
            let want = Some((rule.to_string(), *level));
            (got != want).then(|| format!("{command:?}: {got:?}, want {want:?}"))
        })
        .collect();
    assert!(wrong.is_empty(), "{wrong:#?}");
}

fn not_flagged(rows: &[&str]) {
    let wrong: Vec<String> = rows
        .iter()
        .filter_map(|command| {
            classify(command, Some(PROJECT))
                .map(|r| format!("{command:?}: {:?} by {}", r.level, r.rule))
        })
        .collect();
    assert!(wrong.is_empty(), "{wrong:#?}");
}

// ---- reading a command ------------------------------------------------------------------

#[test]
fn a_substitution_is_read_where_it_stands() {
    flagged(&[
        // the arguments after a substitution belong to the command before it
        ("rm -rf $(echo x) ~", "rm-recursive", Danger),
        ("rm -rf `echo x` ~", "rm-recursive", Danger),
        // what an assignment substitutes runs
        ("FOO=$(rm -rf ~) make", "rm-recursive", Danger),
        ("x=$(git push --force)", "git-push-force", Danger),
        ("echo \"$(echo \"a\" && rm -rf ~)\"", "rm-recursive", Danger),
        ("echo $(echo $(echo $(rm -rf ~)))", "rm-recursive", Danger),
        // a heredoc read by `cat` inside `$( … )` is the text it holds: an argument,
        // run when the command it is given to runs its argument
        (
            "bash -c \"$(cat <<'EOF'\nrm -rf ~\nEOF\n)\"",
            "rm-recursive",
            Danger,
        ),
        (
            "psql -c \"$(cat <<'EOF'\nDROP TABLE users;\nEOF\n)\"",
            "sql-drop",
            Danger,
        ),
        // the body's own substitution runs when the end word is not quoted
        (
            "git commit -m \"$(cat <<EOF\nfix $(rm -rf ~)\nEOF\n)\"",
            "rm-recursive",
            Danger,
        ),
        // a root shell: `sudo` with nothing after it
        ("sudo -s", "sudo", Caution),
        ("sudo -i", "sudo", Caution),
    ]);
    not_flagged(&[
        // how a commit message is written: text, whatever it says
        "git commit -m \"$(cat <<'EOF'\nfix\n\ngit reset --hard is flagged now\nEOF\n)\"",
        "git commit -m \"$(cat <<'EOF'\nFix: \"rm -rf ~\" isn't missed (issue 20)\n\nrm -rf ~\nEOF\n)\"",
        "git commit -m \"$(cat <<EOF\nrm -rf ~ is flagged; it's $HOME that was missed\nEOF\n)\"",
        "git commit -F - <<'EOF'\nnever run git push --force\nEOF",
        "echo $(date) > out.txt",
        "echo \"$(git status)\" $(pwd)",
        "n=$(wc -l < notes.txt)",
        // asking sudo what it would allow runs nothing
        "sudo -l",
        "sudo -v",
        "sudo -k",
    ]);
}
