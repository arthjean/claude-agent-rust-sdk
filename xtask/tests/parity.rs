//! The parity commands, run as the `xtask` binary against a small upstream
//! checkout (a git repository with one commit), ledgers, cases, and pages
//! written by each test.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const EXISTING_PATH: &str = "claude_agent_rust_sdk::query";
const EXISTING_TEST: &str =
    "xtask/tests/parity.rs::this_test_exists_so_a_ledger_can_name_a_real_rust_test";

struct Fixture {
    _directory: tempfile::TempDir,
    root: PathBuf,
}

impl Fixture {
    fn new(exports: &[&str], surface: &str, tests: &str) -> Self {
        let directory = tempfile::tempdir().unwrap();
        let root = directory.path().to_path_buf();
        let quoted: Vec<String> = exports
            .iter()
            .map(|name| format!("    \"{name}\","))
            .collect();
        write(
            &root.join("upstream/src/claude_agent_sdk/__init__.py"),
            &format!("__all__ = [\n{}\n]\n", quoted.join("\n")),
        );
        write(
            &root.join("upstream/tests/test_sample.py"),
            "def test_one():\n    assert True\n",
        );
        write(
            &root.join("upstream/pyproject.toml"),
            "[project]\nname = \"claude-agent-sdk\"\nversion = \"9.8.7\"\n",
        );
        write(
            &root.join("upstream/src/claude_agent_sdk/types.py"),
            "class ClaudeAgentOptions:\n    model: str | None = None\n    cli_path: str | None = None\n",
        );
        commit(&root.join("upstream"));
        write(&root.join("parity/surface.toml"), surface);
        write(&root.join("parity/tests.toml"), tests);
        write(&root.join("parity/differences.toml"), "");
        write(&root.join("parity/behaviors.toml"), "");
        write(
            &root.join("parity/cases/default.json"),
            r#"{"name": "default", "scenario": {}, "prompt": "hi", "options": {"model": "m"}}"#,
        );
        write(
            &root.join("parity/cases/coverage.toml"),
            "[excluded]\ncli_path = \"Set by the drivers.\"\n",
        );
        std::fs::create_dir_all(root.join("parity/scenarios")).unwrap();
        std::fs::copy(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../parity/case.schema.json"),
            root.join("parity/case.schema.json"),
        )
        .unwrap();
        write(
            &root.join("migration.md"),
            "# Guide\n\n<!-- parity:table:begin -->\n<!-- parity:table:end -->\n",
        );
        write(&root.join("parity.md"), PAGE);
        let fixture = Self {
            _directory: directory,
            root,
        };
        for command in ["migration-table", "parity-page"] {
            let output = fixture.run(command, &[]);
            assert!(output.status.success(), "{command}: {}", stderr(&output));
        }
        fixture
    }

    fn run(&self, name: &str, extra: &[&str]) -> Output {
        let mut command = Command::new(xtask());
        command
            .arg(name)
            .arg("--upstream")
            .arg(self.root.join("upstream"))
            .arg("--parity")
            .arg(self.root.join("parity"))
            .arg("--migration")
            .arg(self.root.join("migration.md"))
            .arg("--page")
            .arg(self.root.join("parity.md"))
            .args(extra);
        output(&mut command)
    }
}

/// A private copy of the `xtask` binary, made once per test process before
/// any test runs it. Each `parity-check` of a fixture runs
/// `cargo test --no-run`, and cargo replaces the binary at
/// `CARGO_BIN_EXE_xtask` again on every build, so a test that starts it
/// there while another test builds finds it missing (`ENOENT`) or still
/// open for writing (`ETXTBSY`). Nothing writes the copy after it is made.
/// It lives in `CARGO_TARGET_TMPDIR`, and the copies of earlier runs are
/// removed first.
fn xtask() -> &'static Path {
    static COPY: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();
    COPY.get_or_init(|| {
        let directory = Path::new(env!("CARGO_TARGET_TMPDIR")).join("parity-xtask");
        std::fs::create_dir_all(&directory).unwrap();
        for entry in std::fs::read_dir(&directory).unwrap().flatten() {
            let _ = std::fs::remove_file(entry.path());
        }
        let copy = directory.join(format!(
            "xtask-{}{}",
            std::process::id(),
            std::env::consts::EXE_SUFFIX
        ));
        std::fs::copy(env!("CARGO_BIN_EXE_xtask"), &copy).unwrap();
        copy
    })
}

/// Runs `command`, retrying while the kernel refuses to start the `xtask`
/// copy because a writer still holds it open: a thread that forks while
/// [`xtask`] writes the copy gives its child the open file.
fn output(command: &mut Command) -> Output {
    for _ in 0..200 {
        match command.output() {
            Err(error) if error.kind() == std::io::ErrorKind::ExecutableFileBusy => {
                std::thread::sleep(std::time::Duration::from_millis(50));
            }
            result => return result.unwrap(),
        }
    }
    panic!("the xtask binary stayed busy for 10 seconds");
}

const PAGE: &str = "# Parity\n\nWritten by hand.\n\n<!-- parity:page:begin -->\n<!-- parity:page:end -->\n\n## What Rust adds\n";

/// Makes `directory` a git repository holding one commit of its files.
fn commit(directory: &Path) {
    let git = |arguments: &[&str]| {
        let output = Command::new("git")
            .arg("-C")
            .arg(directory)
            .args([
                "-c",
                "user.name=Fixture",
                "-c",
                "user.email=fixture@example.invalid",
                "-c",
                "commit.gpgsign=false",
            ])
            .args(arguments)
            .output()
            .unwrap();
        assert!(output.status.success(), "git {arguments:?}: {output:?}");
    };
    git(&["init", "--quiet"]);
    git(&["add", "--all"]);
    git(&["commit", "--quiet", "--message", "Upstream"]);
}

fn write(path: &Path, content: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, content).unwrap();
}

fn surface(entries: &[(&str, &str)]) -> String {
    let lines: Vec<String> = entries
        .iter()
        .map(|(name, entry)| format!("{name} = {entry}"))
        .collect();
    format!("[names]\n{}\n", lines.join("\n"))
}

fn tests_ledger(entry: &str) -> String {
    format!("[tests.\"tests/test_sample.py\"]\ntest_one = {entry}\n")
}

fn rust(path: &str) -> String {
    format!("{{ rust = \"{path}\" }}")
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

#[test]
fn this_test_exists_so_a_ledger_can_name_a_real_rust_test() {}

#[test]
fn consistent_ledgers_pass_and_the_report_gives_the_four_shares() {
    let fixture = Fixture::new(
        &["query"],
        &surface(&[("query", &rust(EXISTING_PATH))]),
        &tests_ledger(&rust(EXISTING_TEST)),
    );

    let check = fixture.run("parity-check", &["--deny-pending"]);
    assert!(check.status.success(), "{}", stderr(&check));
    assert!(
        stderr(&check).contains("1 exports and 1 tests are listed"),
        "{}",
        stderr(&check)
    );

    let report = fixture.run("parity-report", &[]);
    assert!(report.status.success(), "{}", stderr(&report));
    let text = String::from_utf8_lossy(&report.stdout).replace("\r\n", "\n");
    for line in [
        "parity/surface.toml: 1 upstream exports",
        "parity/tests.toml: 1 upstream tests",
        "  implemented      1  100.0%",
        "  adapted          0    0.0%",
        "  excluded         0    0.0%",
        "  pending          0    0.0%",
    ] {
        assert!(text.contains(line), "no `{line}` in:\n{text}");
    }
}

#[test]
fn an_export_added_upstream_without_a_ledger_update_fails_the_check_by_name() {
    let fixture = Fixture::new(
        &["query", "BrandNewExport"],
        &surface(&[("query", &rust(EXISTING_PATH))]),
        &tests_ledger(&rust(EXISTING_TEST)),
    );

    let check = fixture.run("parity-check", &[]);

    assert!(!check.status.success());
    assert!(
        stderr(&check)
            .contains("parity/surface.toml: upstream export `BrandNewExport` is not listed"),
        "{}",
        stderr(&check)
    );
}

#[test]
fn a_test_added_upstream_without_a_ledger_update_fails_the_check_by_name() {
    let fixture = Fixture::new(
        &["query"],
        &surface(&[("query", &rust(EXISTING_PATH))]),
        &tests_ledger(&rust(EXISTING_TEST)),
    );
    write(
        &fixture.root.join("upstream/tests/test_added.py"),
        "class TestAdded:\n    def test_new(self):\n        assert True\n",
    );

    let check = fixture.run("parity-check", &[]);

    assert!(!check.status.success());
    assert!(
        stderr(&check).contains(
            "parity/tests.toml: upstream test `tests/test_added.py::TestAdded::test_new` is not \
             listed"
        ),
        "{}",
        stderr(&check)
    );
}

#[test]
fn a_rust_path_that_does_not_exist_fails_the_check() {
    let fixture = Fixture::new(
        &["query", "Missing"],
        &surface(&[
            ("query", &rust(EXISTING_PATH)),
            (
                "Missing",
                &rust("claude_agent_rust_sdk::NoSuchItemAnywhere"),
            ),
        ]),
        &tests_ledger(&rust(EXISTING_TEST)),
    );

    let check = fixture.run("parity-check", &[]);

    assert!(!check.status.success());
    let stderr = stderr(&check);
    assert!(
        stderr.contains(
            "parity/surface.toml: `Missing` names Rust path \
             `claude_agent_rust_sdk::NoSuchItemAnywhere`, which does not exist"
        ),
        "{stderr}"
    );
    assert!(!stderr.contains("`query` names"), "{stderr}");
}

#[test]
fn a_ledger_entry_still_naming_the_former_crate_fails_the_check_by_name() {
    let former = ["claude_agent", "kit"].join("_");
    let fixture = Fixture::new(
        &["query"],
        &surface(&[("query", &rust(&format!("{former}::query")))]),
        &tests_ledger(&rust(EXISTING_TEST)),
    );

    let check = fixture.run("parity-check", &[]);

    assert!(!check.status.success());
    assert!(
        stderr(&check).contains(&format!(
            "parity/surface.toml: `query` names Rust path `{former}::query`, which does not exist"
        )),
        "{}",
        stderr(&check)
    );
}

#[test]
fn a_rust_test_that_does_not_exist_fails_the_check() {
    let fixture = Fixture::new(
        &["query"],
        &surface(&[("query", &rust(EXISTING_PATH))]),
        &tests_ledger(&rust("xtask/tests/parity.rs::no_such_test_anywhere")),
    );

    let check = fixture.run("parity-check", &[]);

    assert!(!check.status.success());
    assert!(
        stderr(&check).contains(
            "parity/tests.toml: `tests/test_sample.py::test_one` names Rust path \
             `xtask/tests/parity.rs::no_such_test_anywhere`, which does not exist"
        ),
        "{}",
        stderr(&check)
    );
}

#[test]
fn a_test_of_another_platform_is_checked_against_the_sources() {
    let elsewhere = if cfg!(windows) { "unix" } else { "windows" };
    let declared = Fixture::new(
        &["query"],
        &surface(&[("query", &rust(EXISTING_PATH))]),
        &tests_ledger(&rust(&format!(
            "xtask/tests/parity.rs::compiled_on_{elsewhere}_only @{elsewhere}"
        ))),
    );
    let check = declared.run("parity-check", &[]);
    assert!(check.status.success(), "{}", stderr(&check));

    let compiled_here = Fixture::new(
        &["query"],
        &surface(&[("query", &rust(EXISTING_PATH))]),
        &tests_ledger(&rust(&format!("{EXISTING_TEST} @{elsewhere}"))),
    );
    let check = compiled_here.run("parity-check", &[]);
    assert!(!check.status.success());
    assert!(
        stderr(&check)
            .contains("which is compiled on this platform too, so its platform suffix is wrong"),
        "{}",
        stderr(&check)
    );

    let undeclared = "xtask/tests/parity.rs::declared_on_no_platform";
    let missing = Fixture::new(
        &["query"],
        &surface(&[("query", &rust(EXISTING_PATH))]),
        &tests_ledger(&rust(&format!("{undeclared} @{elsewhere}"))),
    );
    let check = missing.run("parity-check", &[]);
    assert!(!check.status.success());
    assert!(
        stderr(&check).contains(&format!(
            "parity/tests.toml: `tests/test_sample.py::test_one` names Rust path \
             `{undeclared} @{elsewhere}`, which does not exist"
        )),
        "{}",
        stderr(&check)
    );
}

#[test]
fn a_pending_entry_passes_by_default_and_fails_with_deny_pending() {
    let fixture = Fixture::new(
        &["query"],
        &surface(&[("query", &rust(EXISTING_PATH))]),
        &tests_ledger("{ pending = \"not ported yet\" }"),
    );

    let lenient = fixture.run("parity-check", &[]);
    assert!(lenient.status.success(), "{}", stderr(&lenient));

    let strict = fixture.run("parity-check", &["--deny-pending"]);
    assert!(!strict.status.success());
    assert!(
        stderr(&strict).contains("`tests/test_sample.py::test_one` is pending: not ported yet"),
        "{}",
        stderr(&strict)
    );
}

#[test]
fn a_migration_table_out_of_date_with_the_ledger_fails_the_check() {
    let fixture = Fixture::new(
        &["query"],
        &surface(&[("query", &rust(EXISTING_PATH))]),
        &tests_ledger(&rust(EXISTING_TEST)),
    );
    let guide = fixture.root.join("migration.md");
    let table = std::fs::read_to_string(&guide).unwrap();
    assert!(
        table.contains("| `query` | `claude_agent_rust_sdk::query` |"),
        "{table}"
    );
    write(
        &guide,
        "# Guide\n\n<!-- parity:table:begin -->\n<!-- parity:table:end -->\n",
    );

    let check = fixture.run("parity-check", &[]);

    assert!(!check.status.success());
    assert!(
        stderr(&check).contains("run `cargo xtask migration-table`"),
        "{}",
        stderr(&check)
    );
}

#[test]
fn an_adapted_entry_is_resolved_reported_apart_and_rendered_with_its_note() {
    let adapted =
        format!("{{ adapted = \"{EXISTING_PATH}\", note = \"A stream where Python yields.\" }}");
    let fixture = Fixture::new(
        &["query", "Gone"],
        &surface(&[
            ("query", &adapted),
            (
                "Gone",
                "{ adapted = \"claude_agent_rust_sdk::NoSuchAdaptedItem\", note = \"Moved.\" }",
            ),
        ]),
        &tests_ledger(&rust(EXISTING_TEST)),
    );

    let check = fixture.run("parity-check", &[]);
    assert!(!check.status.success());
    let text = stderr(&check);
    assert!(
        text.contains(
            "parity/surface.toml: `Gone` names Rust path `claude_agent_rust_sdk::NoSuchAdaptedItem`, which does not exist"
        ),
        "{text}"
    );
    assert!(!text.contains("`query` names"), "{text}");

    let report = fixture.run("parity-report", &[]);
    assert!(report.status.success(), "{}", stderr(&report));
    let text = String::from_utf8_lossy(&report.stdout).replace("\r\n", "\n");
    for line in [
        "parity/surface.toml: 2 upstream exports",
        "  implemented      0    0.0%",
        "  adapted          2  100.0%",
    ] {
        assert!(text.contains(line), "no `{line}` in:\n{text}");
    }

    let guide = std::fs::read_to_string(fixture.root.join("migration.md")).unwrap();
    assert!(
        guide.contains(
            "| `query` | `claude_agent_rust_sdk::query` | Adapted: A stream where Python yields. |"
        ),
        "{guide}"
    );
}

#[test]
fn an_adapted_entry_without_a_note_fails_the_check_by_name() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    write(
        &root.join("upstream/src/claude_agent_sdk/__init__.py"),
        "__all__ = [\"query\"]\n",
    );
    write(
        &root.join("upstream/tests/test_sample.py"),
        "def test_one():\n    pass\n",
    );
    write(
        &root.join("parity/surface.toml"),
        &surface(&[("query", &format!("{{ adapted = \"{EXISTING_PATH}\" }}"))]),
    );
    write(
        &root.join("parity/tests.toml"),
        &tests_ledger(&rust(EXISTING_TEST)),
    );

    let check = output(
        Command::new(xtask())
            .arg("parity-check")
            .arg("--upstream")
            .arg(root.join("upstream"))
            .arg("--parity")
            .arg(root.join("parity")),
    );

    assert!(!check.status.success());
    assert!(
        stderr(&check).contains(
            "parity/surface.toml: `query` is adapted but has no `note` saying how the Rust item differs"
        ),
        "{}",
        stderr(&check)
    );
}

fn page(fixture: &Fixture) -> String {
    std::fs::read_to_string(fixture.root.join("parity.md"))
        .unwrap()
        .replace("\r\n", "\n")
}

fn consistent() -> Fixture {
    Fixture::new(
        &["query"],
        &surface(&[("query", &rust(EXISTING_PATH))]),
        &tests_ledger(&rust(EXISTING_TEST)),
    )
}

#[test]
fn the_page_states_the_upstream_version_commit_counts_and_coverage() {
    let fixture = consistent();
    let commit = Command::new("git")
        .arg("-C")
        .arg(fixture.root.join("upstream"))
        .args(["rev-parse", "HEAD"])
        .output()
        .unwrap();
    let commit = String::from_utf8_lossy(&commit.stdout).trim().to_owned();

    let text = page(&fixture);
    for expected in [
        "# Parity\n\nWritten by hand.\n\n<!-- parity:page:begin -->\n## Three-way score",
        "| **Behaviors** | no scored row | - | 0 | 0 |",
        "\n## What was compared",
        &format!("Python Claude Agent SDK 9.8.7, at upstream commit `{commit}`, committed on "),
        "| Implemented | 1 (100.0%) | 1 (100.0%) |",
        "| Adapted | 0 (0.0%) | 0 (0.0%) |",
        "| Total | 1 | 1 |",
        "plays 1 case through",
        "The cases set 1 of the 2 fields of `ClaudeAgentOptions`; 1 is excluded",
        "0 differences are reviewed and accepted",
        "## Not yet classified (0)",
        "<!-- parity:page:end -->\n\n## What Rust adds\n",
    ] {
        assert!(text.contains(expected), "no `{expected}` in:\n{text}");
    }
    let check = fixture.run("parity-check", &["--deny-pending"]);
    assert!(check.status.success(), "{}", stderr(&check));
}

#[test]
fn a_stale_page_fails_the_check_and_page_check_only_compares() {
    let fixture = consistent();
    write(
        &fixture.root.join("parity/differences.toml"),
        "[unclassified.later]\nsource = \"4.4 item 10\"\nsummary = \"Budget spelling.\"\n",
    );
    let before = page(&fixture);

    let check = fixture.run("parity-page", &["--check"]);
    assert!(!check.status.success());
    assert!(
        stderr(&check).contains("is out of date with the ledgers; run `cargo xtask parity-page`"),
        "{}",
        stderr(&check)
    );
    assert_eq!(page(&fixture), before);
    let check = fixture.run("parity-check", &[]);
    assert!(!check.status.success());
    assert!(
        stderr(&check).contains("run `cargo xtask parity-page`"),
        "{}",
        stderr(&check)
    );

    let write_page = fixture.run("parity-page", &[]);
    assert!(write_page.status.success(), "{}", stderr(&write_page));
    let text = page(&fixture);
    assert!(text.contains("## Not yet classified (1)"), "{text}");
    assert!(
        text.contains("| 4.4 item 10 | Budget spelling. |"),
        "{text}"
    );
    let check = fixture.run("parity-check", &[]);
    assert!(check.status.success(), "{}", stderr(&check));
}

#[test]
fn a_behavior_entry_naming_a_missing_rust_test_fails_the_check_by_name() {
    let fixture = consistent();
    let entry = |test: &str| {
        format!(
            "[behavior.kept]\nsummary = \"An unknown message\"\npython = \"Skipped.\"\nrust = \"Kept.\"\n\
             ref = \"tests/test_sample.py:1-2\"\nanchor = \"def test_one\"\ncategory = \"rust-more-robust\"\nreason = \"No loss.\"\n\
             test = \"{test}\"\n"
        )
    };
    write(
        &fixture.root.join("parity/differences.toml"),
        &entry("xtask/tests/parity.rs::no_such_behavior_test"),
    );

    let check = fixture.run("parity-check", &[]);
    assert!(!check.status.success());
    assert!(
        stderr(&check).contains(
            "parity/differences.toml: `behavior.kept` names Rust test \
             `xtask/tests/parity.rs::no_such_behavior_test`, which does not exist"
        ),
        "{}",
        stderr(&check)
    );

    write(
        &fixture.root.join("parity/differences.toml"),
        &entry(EXISTING_TEST),
    );
    let write_page = fixture.run("parity-page", &[]);
    assert!(write_page.status.success(), "{}", stderr(&write_page));
    let text = page(&fixture);
    assert!(
        text.contains("### Rust handles what stops Python (1)"),
        "{text}"
    );
    assert!(
        text.contains(&format!(
            "| An unknown message | Skipped. (upstream `tests/test_sample.py:1-2`) | not compared | Kept. | No loss. | `{EXISTING_TEST}` |"
        )),
        "{text}"
    );
    let check = fixture.run("parity-check", &[]);
    assert!(check.status.success(), "{}", stderr(&check));
}

#[test]
fn a_hand_written_claim_of_full_parity_fails_the_check() {
    let fixture = consistent();
    let boastful = page(&fixture).replace("Written by hand.", "Full parity with upstream.");
    write(&fixture.root.join("parity.md"), &boastful);

    let check = fixture.run("parity-check", &[]);

    assert!(!check.status.success());
    assert!(
        stderr(&check).contains("the hand-written text claims `full parity`"),
        "{}",
        stderr(&check)
    );
}

#[test]
fn a_claim_of_parity_in_the_migration_guide_fails_the_check_too() {
    let fixture = consistent();
    let guide = std::fs::read_to_string(fixture.root.join("migration.md")).unwrap();
    write(
        &fixture.root.join("migration.md"),
        &format!("The crate is at parity with the Python SDK.\n\n{guide}"),
    );

    let check = fixture.run("parity-check", &[]);

    assert!(!check.status.success());
    assert!(
        stderr(&check).contains("migration.md: the hand-written text claims `at parity with`"),
        "{}",
        stderr(&check)
    );
}

#[cfg(windows)]
#[test]
fn compiled_on_windows_only() {}

#[cfg(unix)]
#[test]
fn compiled_on_unix_only() {}

#[test]
#[ignore = "named by a fixture ledger: parity-check refuses an ignored test"]
fn this_ignored_test_is_named_by_a_fixture() {}

#[test]
fn a_ledger_naming_an_ignored_test_fails_the_check() {
    let fixture = Fixture::new(
        &["query"],
        &surface(&[("query", &rust(EXISTING_PATH))]),
        &tests_ledger(&rust(
            "xtask/tests/parity.rs::this_ignored_test_is_named_by_a_fixture",
        )),
    );

    let check = fixture.run("parity-check", &[]);

    assert!(!check.status.success());
    assert!(
        stderr(&check).contains("which is `#[ignore]`d and run by no step of the CI workflow"),
        "{}",
        stderr(&check)
    );
}

/// One table of a fixture `parity/behaviors.toml`.
fn row(table: &str, id: &str, area: &str, rule: &str, status: &str, extra: &str) -> String {
    let behavior_keys = if table == "behaviors" {
        "class = \"W\"\npython = \"p\"\ntarget = \"t\"\n"
    } else {
        ""
    };
    format!(
        "[{table}.{id}]\narea = \"{area}\"\nbehavior = \"b\"\ntypescript = \"t\"\nrust = \"r\"\n\
         {behavior_keys}rule = \"{rule}\"\nstatus = \"{status}\"\n{extra}\n"
    )
}

fn aligned(table: &str, id: &str, area: &str) -> String {
    row(
        table,
        id,
        area,
        "R2",
        "aligned",
        &format!("evidence = \"{EXISTING_TEST}\""),
    )
}

fn gap(table: &str, id: &str, area: &str) -> String {
    row(table, id, area, "R2", "gap", "story = \"US-101\"")
}

fn with_behaviors(text: &str) -> Fixture {
    let fixture = consistent();
    write(&fixture.root.join("parity/behaviors.toml"), text);
    let output = fixture.run("parity-page", &[]);
    assert!(output.status.success(), "{}", stderr(&output));
    fixture
}

fn stdout(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).replace("\r\n", "\n")
}

fn check_fails_with(fixture: &Fixture, needle: &str) {
    let check = fixture.run("parity-check", &[]);
    assert!(!check.status.success(), "{needle}: the check passed");
    assert!(
        stderr(&check).contains(needle),
        "{needle}: {}",
        stderr(&check)
    );
}

fn scored_fixture() -> String {
    [
        aligned("behaviors", "A1", "a"),
        aligned("behaviors", "A2", "a"),
        aligned("behaviors", "A3", "a"),
        gap("behaviors", "A4", "a"),
        aligned("behaviors", "B1", "b"),
        row(
            "behaviors",
            "B2",
            "b",
            "R4",
            "out",
            "reason = \"API shape\"",
        ),
        row(
            "behaviors",
            "B3",
            "b",
            "R5-excluded",
            "excluded",
            "reason = \"alpha\"",
        ),
        aligned("features", "TS-001", "option"),
        gap("features", "TS-002", "option"),
        row(
            "features",
            "TS-003",
            "option",
            "R5-excluded",
            "excluded",
            "reason = \"alpha\"",
        ),
    ]
    .concat()
}

#[test]
fn parity_score_prints_each_area_the_total_and_the_features() {
    let fixture = with_behaviors(&scored_fixture());
    let output = fixture.run("parity-score", &[]);
    assert!(output.status.success(), "{}", stderr(&output));
    let text = stdout(&output);
    for line in [
        "  a              3 of 4    aligned       75/100\n",
        "  b              1 of 1    aligned      100/100\n",
        "  total          4 of 5    aligned       80/100\n",
        "  out of score: 1\n  excluded: 1\n",
        "  features       1 of 2    implemented   50/100\n",
    ] {
        assert!(text.contains(line), "no `{line}` in:\n{text}");
    }
    let page = page(&fixture);
    for line in [
        "| a | 3 of 4 | 75/100 | 0 | 0 |",
        "| b | 1 of 1 | 100/100 | 1 | 1 |",
        "| **Behaviors** | 4 of 5 | 80/100 | 1 | 1 |",
        "1 of 2 (50/100), implemented of in scope",
    ] {
        assert!(page.contains(line), "no `{line}` in:\n{page}");
    }
    let check = fixture.run("parity-check", &[]);
    assert!(check.status.success(), "{}", stderr(&check));
}

#[test]
fn deny_gaps_fails_while_a_gap_remains_and_names_it_with_its_story() {
    let fixture = with_behaviors(&scored_fixture());
    let denied = fixture.run("parity-score", &["--deny-gaps"]);
    assert!(!denied.status.success());
    assert!(
        stderr(&denied).contains("`behaviors.A4` is a gap, closed by US-101"),
        "{}",
        stderr(&denied)
    );

    let fixture = with_behaviors(&aligned("behaviors", "A1", "a"));
    let passed = fixture.run("parity-score", &["--deny-gaps"]);
    assert!(passed.status.success(), "{}", stderr(&passed));
}

#[test]
fn a_ledger_the_loader_rejects_prints_no_score_and_fails_the_check_by_table_and_key() {
    let fixture = with_behaviors(&aligned("behaviors", "A1", "a"));
    write(
        &fixture.root.join("parity/behaviors.toml"),
        &(aligned("behaviors", "A1", "a") + "colour = \"red\"\n"),
    );
    let score = fixture.run("parity-score", &[]);
    assert!(!score.status.success());
    assert!(stdout(&score).is_empty(), "{}", stdout(&score));
    assert!(
        stderr(&score).contains("behaviors.A1: unknown key `colour`"),
        "{}",
        stderr(&score)
    );
    check_fails_with(&fixture, "behaviors.A1: unknown key `colour`");
}

#[test]
fn an_aligned_row_whose_test_does_not_exist_fails_the_check_by_row_and_test() {
    let fixture = with_behaviors(&row(
        "behaviors",
        "A1",
        "a",
        "R2",
        "aligned",
        "evidence = \"xtask/tests/parity.rs::no_such_test\"",
    ));
    check_fails_with(
        &fixture,
        "`behaviors.A1` names Rust test `xtask/tests/parity.rs::no_such_test`, which does not exist",
    );
    let fixture = with_behaviors(&row(
        "behaviors",
        "A1",
        "a",
        "R2",
        "aligned",
        "evidence = \"xtask/tests/parity.rs::this_ignored_test_is_named_by_a_fixture\"",
    ));
    check_fails_with(&fixture, "run by no step of the CI workflow");
}

#[test]
fn the_audit_evidence_is_accepted_only_on_a_key_of_the_baseline() {
    let audit = row(
        "behaviors",
        "A1",
        "a",
        "R2",
        "aligned",
        "evidence = \"audit-2026-12-03\"",
    );
    let fixture = with_behaviors(&audit);
    check_fails_with(
        &fixture,
        "a row aligned after the import names a test or a case",
    );
    write(
        &fixture.root.join("parity/behaviors-baseline.txt"),
        "# Written by the import.\nbehaviors.A1\n",
    );
    let check = fixture.run("parity-check", &[]);
    assert!(check.status.success(), "{}", stderr(&check));

    write(
        &fixture.root.join("parity/behaviors-baseline.txt"),
        "behaviors.A1\nbehaviors.GONE\n",
    );
    check_fails_with(
        &fixture,
        "parity/behaviors-baseline.txt: `behaviors.GONE` names no table",
    );
}

#[test]
fn a_case_evidence_that_names_no_file_fails_the_check() {
    let fixture = with_behaviors(&row(
        "behaviors",
        "A1",
        "a",
        "R2",
        "aligned",
        "evidence = \"parity/cases/no-such-case.json\"",
    ));
    check_fails_with(
        &fixture,
        "`behaviors.A1` names case `parity/cases/no-such-case.json`, which does not exist",
    );
    let fixture = with_behaviors(&row(
        "behaviors",
        "A1",
        "a",
        "R2",
        "aligned",
        "evidence = \"parity/cases/default.json\"",
    ));
    let check = fixture.run("parity-check", &[]);
    assert!(check.status.success(), "{}", stderr(&check));
}

#[test]
fn a_story_that_is_no_heading_of_the_prd_fails_the_check() {
    let fixture = with_behaviors(&row(
        "behaviors",
        "A1",
        "a",
        "R2",
        "gap",
        "story = \"US-999\"",
    ));
    check_fails_with(
        &fixture,
        "`behaviors.A1` names story US-999, which is no `#### US-999:` heading",
    );
}

fn floor_entry(category: &str, reason: &str, rows: &str) -> String {
    format!(
        "[behavior.guard]\nsummary = \"A guard\"\npython = \"None.\"\nrust = \"Kept.\"\n\
         ref = \"tests/test_sample.py:1-2\"\nanchor = \"def test_one\"\ncategory = \"{category}\"\n\
         reason = \"{reason}\"\ntest = \"{EXISTING_TEST}\"\nrows = {rows}\n"
    )
}

fn r0(status: &str) -> String {
    let extra = if status == "gap" {
        "story = \"US-118\"".to_owned()
    } else {
        format!("evidence = \"{EXISTING_TEST}\"")
    };
    row("behaviors", "CT10", "control", "R0", status, &extra)
}

#[test]
fn an_aligned_r0_row_needs_a_rust_floor_entry_and_a_gap_does_not() {
    let fixture = with_behaviors(&r0("aligned"));
    check_fails_with(
        &fixture,
        "`behaviors.CT10` is an aligned R0 row that no `rust-floor` entry",
    );

    let fixture = with_behaviors(&r0("gap"));
    let check = fixture.run("parity-check", &[]);
    assert!(check.status.success(), "{}", stderr(&check));

    let fixture = with_behaviors(&r0("aligned"));
    write(
        &fixture.root.join("parity/differences.toml"),
        &floor_entry("rust-floor", "Clause R0(d) keeps it.", "[\"CT10\"]"),
    );
    let output = fixture.run("parity-page", &[]);
    assert!(output.status.success(), "{}", stderr(&output));
    let check = fixture.run("parity-check", &[]);
    assert!(check.status.success(), "{}", stderr(&check));
}

#[test]
fn the_rows_of_a_difference_entry_are_checked_against_the_ledger_and_clause_r0() {
    let cases = [
        (
            floor_entry("rust-floor", "Clause R0(d).", "[\"CT10\", \"XX1\"]"),
            "`behavior.guard` names row `XX1`, which is no table",
        ),
        (
            floor_entry("rust-more-robust", "Clause R0(d).", "[\"CT10\"]"),
            "`behavior.guard` names a row ruled R0, so its category is `rust-floor`",
        ),
        (
            floor_entry("rust-floor", "Kept.", "[\"CT10\"]"),
            "`behavior.guard` names a row ruled R0, so its `reason` cites R0",
        ),
        (
            floor_entry("rust-floor", "Clause R0(d).", "[\"A1\"]"),
            "`behavior.guard` is `rust-floor` but its `rows` name no row ruled R0",
        ),
    ];
    for (entry, needle) in cases {
        let fixture = with_behaviors(&(r0("aligned") + &aligned("behaviors", "A1", "a")));
        write(&fixture.root.join("parity/differences.toml"), &entry);
        check_fails_with(&fixture, needle);
    }
}

#[test]
fn a_hand_written_score_of_100_fails_the_check() {
    let fixture = consistent();
    let boastful = page(&fixture).replace("Written by hand.", "The port scores 100/100.");
    write(&fixture.root.join("parity.md"), &boastful);
    check_fails_with(&fixture, "the hand-written text claims `100/100`");
}

fn typescript_entry(rows: &str, reason: &str) -> String {
    format!(
        "[wire.bun]\ncase = \"*\"\nlocation = \"env BUN_ENABLE_CRASH_REPORTING\"\n\
         typescript = '\"0\"'\ncategory = \"typescript-differs\"\nreason = \"{reason}\"\nrows = {rows}\n"
    )
}

#[test]
fn a_typescript_differs_entry_names_a_gap_or_a_row_that_keeps_the_shared_value() {
    let rows = row(
        "behaviors",
        "D25",
        "wire",
        "R1",
        "aligned",
        &format!("evidence = \"{EXISTING_TEST}\""),
    ) + &aligned("behaviors", "A1", "a")
        + &gap("behaviors", "G1", "a");
    let fixture = with_behaviors(&rows);
    write(
        &fixture.root.join("parity/differences.toml"),
        &typescript_entry("[\"D25\"]", "The CLI decides."),
    );
    let page = fixture.run("parity-page", &[]);
    assert!(page.status.success(), "{}", stderr(&page));
    let check = fixture.run("parity-check", &[]);
    assert!(check.status.success(), "{}", stderr(&check));

    for (rows_of_entry, reason, needle) in [
        (
            "[\"A1\"]",
            "Shared.",
            "`wire.bun` is `typescript-differs`, so its row `A1` is a gap or keeps the value Rust \
             and Python share (R0, R1, R3b, R3c, R3d, R4), not R2",
        ),
        (
            "[\"G1\"]",
            "Moves later.",
            "`wire.bun` names the gap row `G1`, so its `reason` names US-101",
        ),
    ] {
        let fixture = with_behaviors(&rows);
        write(
            &fixture.root.join("parity/differences.toml"),
            &typescript_entry(rows_of_entry, reason),
        );
        check_fails_with(&fixture, needle);
    }
}
