use ccvista_core::state::Slice;
use ccvista_core::state::testruns::{detect, parse_output};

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
        ("pytest", 1, Some(true))
    );
    let (claims, _, _) = state_of("claims.jsonl");
    assert!(
        claims
            .tests
            .all()
            .iter()
            .any(|r| r.run.failed == 3 && r.ok == Some(false))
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

#[test]
fn tests_go_counts_one_thing() {
    // three tests fail in one package, two packages pass
    let out = "--- FAIL: TestA (0.00s)\n--- FAIL: TestB (0.00s)\n--- FAIL: TestC (0.00s)\nFAIL\nFAIL\tpkg/x\t0.5s\nok  \tpkg/y\t0.1s\nok  \tpkg/z\t0.1s\n";
    let r = parse_output("go", out);
    println!("go: passed {} failed {}", r.passed, r.failed);
    // "2 passed" are packages, "3 failed" are tests
    assert!(
        !(r.passed == 2 && r.failed == 3),
        "packages and tests mixed in one line"
    );
    // tests only: three failed, and without -v no passed test is named
    assert_eq!((r.passed, r.failed, r.errors), (0, 3, 0));
}

#[test]
fn tests_pytest_summary_with_colour_is_read() {
    let out = "\u{1b}[31m==== \u{1b}[31m\u{1b}[1m2 failed\u{1b}[0m, \u{1b}[32m150 passed\u{1b}[0m\u{1b}[31m in 51.21s\u{1b}[0m\u{1b}[31m ====\u{1b}[0m";
    let r = parse_output("pytest", out);
    println!(
        "pytest colour: parsed {} passed {} failed {}",
        r.parsed, r.passed, r.failed
    );
    assert!(r.parsed && r.failed == 2 && r.passed == 150);
}
