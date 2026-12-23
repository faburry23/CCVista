use ccboard_core::state::Slice;
use ccboard_core::state::testruns::{detect, parse_output};

use super::state_of;

#[test]
fn test_runs_from_commands() {
    let (state, _, _) = state_of("mixed.jsonl");
    let runs = state.tests.all();
    assert_eq!(runs.len(), 1);
    assert_eq!(
        (
            runs[0].run.framework.as_str(),
            runs[0].run.passed,
            runs[0].ok
        ),
        ("pytest", 1, true)
    );
    let (claims, _, _) = state_of("claims.jsonl");
    assert!(
        claims
            .tests
            .all()
            .iter()
            .any(|r| r.run.failed == 3 && !r.ok)
    );
}

#[test]
fn snapshot() {
    let (state, _, _) = state_of("claims.jsonl");
    insta::assert_json_snapshot!("tests", state.tests.snapshot());
}

#[test]
fn tests_a_jest_suite_that_failed_to_run_is_not_passed() {
    let out = "FAIL src/b.test.ts\n  ● Test suite failed to run\n\n    SyntaxError: Unexpected token\n\nPASS src/a.test.ts\n\nTest Suites: 1 failed, 1 passed, 2 total\nTests:       5 passed, 5 total\n";
    let r = parse_output("jest", out);
    println!(
        "jest: passed {} failed {} ok {}",
        r.passed,
        r.failed,
        r.ok()
    );
    assert!(!r.ok());
    // the suite that did not load is an error outside the tests; the counts stay
    assert_eq!((r.passed, r.failed, r.errors), (5, 0, 1));
}

#[test]
fn tests_a_vitest_file_that_failed_to_run_is_not_passed() {
    let out = " FAIL  src/b.test.ts [ src/b.test.ts ]\nError: Failed to load\n\n Test Files  1 failed | 1 passed (2)\n      Tests  5 passed (5)\n";
    let r = parse_output("vitest", out);
    println!(
        "vitest: passed {} failed {} ok {}",
        r.passed,
        r.failed,
        r.ok()
    );
    assert!(!r.ok());
    // the suite that did not load is an error outside the tests; the counts stay
    assert_eq!((r.passed, r.failed, r.errors), (5, 0, 1));
}

#[test]
fn tests_commands_that_run_no_test_are_no_test_runs() {
    let not_runs = [
        "pip install pytest",
        "grep -rn \"cargo test\" docs/",
        "git commit -m \"add vitest config\"",
        "cargo test --no-run",
        "cat jest.config.js",
        "which pytest",
        "echo \"then run go test ./...\"",
        "git log --oneline --grep 'npm test'",
        "rg -n 'pytest' pyproject.toml",
        "cargo nextest list",
    ];
    let wrong: Vec<&str> = not_runs
        .iter()
        .copied()
        .filter(|c| detect(c).is_some())
        .collect();
    println!("taken for test runs: {wrong:#?}");
    assert!(wrong.is_empty());
}

#[test]
fn tests_real_runners_are_seen() {
    let runs = [
        "make test",
        "npx mocha",
        "bundle exec rspec",
        "dotnet test",
        "mvn test",
        "./gradlew test",
        "deno test",
        "bun test",
        "python -m unittest",
        "tox",
        "uv run nox -s tests",
        "swift test",
        "npx playwright test",
        "phpunit",
        "ctest",
    ];
    let missed: Vec<&str> = runs
        .iter()
        .copied()
        .filter(|c| detect(c).is_none())
        .collect();
    println!("runners not seen: {missed:#?}");
    assert!(missed.is_empty());
}
