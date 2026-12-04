//! `cargo xtask parity-diff`: the differential parity harness.
//!
//! Every case of `parity/cases` is played by two drivers, one per SDK,
//! against `fake-claude`, which records what it received, while each
//! driver journals what the application observed. The two recordings
//! (`compare`) and the two journals (`journal`) are compared after
//! normalization, and every difference must be excused by an entry of
//! `parity/differences.toml` (`ledger`). The run fails on a difference no entry covers, on an entry
//! that covers nothing, on a case a driver does not support, on a driver
//! that fails or times out, and when Python or a dependency of the Python
//! driver is missing; it never reports a match for a side that did not
//! run. `parity/README.md` documents the format and the rules.
//!
//! With `--typescript`, a third driver, `parity/drivers/ts_driver.mjs`,
//! plays each case through the TypeScript SDK that `parity-fetch`
//! installs (`typescript`), between the Python and the Rust driver. Each
//! pair of sides is compared, the TypeScript journal by presence
//! (`journal::compare_raw`), and `merge` gives each difference its three
//! values, which an entry must all match. A case marked
//! `typescript_unsupported` is compared on Python and Rust alone; a full
//! run still plays it through the TypeScript driver, and fails when that
//! driver plays it to the end, so a mark that is no longer needed is
//! caught. A missing Node fails the run before the first case.
//!
//! Options: `--python <path>` (default: `PARITY_PYTHON`, then `python3`,
//! then `python`), `--typescript`, `--node <path>` (default:
//! `PARITY_NODE`, then `node`), `--timeout <seconds>` (default 30),
//! `--repeat <n>` (run the corpus `n` times and require identical
//! results), `--coverage` (report which option fields the cases set and
//! which they make observable, see `coverage` and `observe`; it runs every
//! case several times through the Python and Rust drivers only, so it
//! needs Python too), `--upstream <path>`, `--parity <path>`, and case
//! names to run only those cases (the stale-entry and stale-mark checks
//! are then skipped).

pub(crate) mod case;
mod compare;
pub(crate) mod coverage;
mod journal;
pub(crate) mod ledger;
mod merge;
mod observe;
mod requirements;
mod runner;
pub(crate) mod typescript;

use std::collections::BTreeSet;
use std::ffi::OsString;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};
use std::time::Duration;

use serde_json::Value;

use case::Case;
use compare::{Difference, Normalizer, show};
use ledger::Ledger;
use runner::{Driver, Outcome};

const DEFAULT_TIMEOUT: Duration = Duration::from_secs(30);
const MINIMUM_PYTHON: (u32, u32) = (3, 10);
const PYTHON_IMPORTS: &str = "import anyio, sniffio, mcp, jsonschema, claude_agent_sdk";

struct Settings {
    root: PathBuf,
    upstream: PathBuf,
    parity: PathBuf,
    python: Option<PathBuf>,
    timeout: Duration,
    repeat: usize,
    coverage: bool,
    check_requirements: bool,
    typescript: bool,
    node: Option<PathBuf>,
    cases: Vec<String>,
}

fn parse(arguments: &[String]) -> Result<Settings, String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .map_or_else(|| PathBuf::from("."), Path::to_path_buf);
    let mut settings = Settings {
        upstream: root.join("upstream").join("claude-agent-sdk-python"),
        parity: root.join("parity"),
        root,
        python: None,
        timeout: DEFAULT_TIMEOUT,
        repeat: 1,
        coverage: false,
        check_requirements: false,
        typescript: false,
        node: None,
        cases: Vec::new(),
    };
    let mut rest = arguments.iter();
    while let Some(argument) = rest.next() {
        let mut value = |name: &str| {
            rest.next()
                .cloned()
                .ok_or_else(|| format!("{name} needs a value"))
        };
        match argument.as_str() {
            "--upstream" => settings.upstream = PathBuf::from(value("--upstream")?),
            "--parity" => settings.parity = PathBuf::from(value("--parity")?),
            "--python" => settings.python = Some(PathBuf::from(value("--python")?)),
            "--timeout" => {
                let seconds: u64 = value("--timeout")?
                    .parse()
                    .map_err(|_| "--timeout needs a number of seconds".to_owned())?;
                settings.timeout = Duration::from_secs(seconds);
            }
            "--repeat" => {
                settings.repeat = value("--repeat")?
                    .parse()
                    .ok()
                    .filter(|count| *count > 0)
                    .ok_or_else(|| "--repeat needs a positive number".to_owned())?;
            }
            "--coverage" => settings.coverage = true,
            "--typescript" => settings.typescript = true,
            "--node" => settings.node = Some(PathBuf::from(value("--node")?)),
            "--check-requirements" => settings.check_requirements = true,
            option if option.starts_with("--") => return Err(format!("unknown option {option}")),
            name => settings.cases.push(name.to_owned()),
        }
    }
    Ok(settings)
}

fn check_submodule(upstream: &Path) -> Result<(), String> {
    if upstream
        .join("src")
        .join("claude_agent_sdk")
        .join("__init__.py")
        .is_file()
    {
        Ok(())
    } else {
        Err(format!(
            "upstream submodule is empty: run git submodule update --init ({} has no src/claude_agent_sdk)",
            upstream.display()
        ))
    }
}

fn python_version(python: &Path) -> Option<(u32, u32)> {
    let output = Command::new(python)
        .args(["-c", "import sys; print('%d.%d' % sys.version_info[:2])"])
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&output.stdout);
    let (major, minor) = text.trim().split_once('.')?;
    Some((major.parse().ok()?, minor.parse().ok()?))
}

fn find_python(settings: &Settings) -> Result<PathBuf, String> {
    let candidates: Vec<PathBuf> = match (&settings.python, std::env::var_os("PARITY_PYTHON")) {
        (Some(python), _) => vec![python.clone()],
        (None, Some(python)) => vec![PathBuf::from(python)],
        (None, None) => vec![PathBuf::from("python3"), PathBuf::from("python")],
    };
    for candidate in &candidates {
        if python_version(candidate).is_some_and(|version| version >= MINIMUM_PYTHON) {
            return Ok(candidate.clone());
        }
    }
    let tried: Vec<String> = candidates
        .iter()
        .map(|path| path.display().to_string())
        .collect();
    Err(format!(
        "python {}.{} or later not found (tried {})",
        MINIMUM_PYTHON.0,
        MINIMUM_PYTHON.1,
        tried.join(", ")
    ))
}

fn python_driver(settings: &Settings, python: PathBuf) -> Driver {
    Driver {
        side: "python",
        program: python,
        arguments: vec![
            settings
                .parity
                .join("drivers")
                .join("python_driver.py")
                .into_os_string(),
        ],
        env: vec![(
            "PYTHONPATH".to_owned(),
            settings.upstream.join("src").into_os_string(),
        )],
    }
}

fn check_python_imports(driver: &Driver) -> Result<(), String> {
    let mut command = Command::new(&driver.program);
    command.args(["-c", PYTHON_IMPORTS]).env_clear();
    for name in ["PATH", "SYSTEMROOT", "HOME", "USERPROFILE"] {
        if let Some(value) = std::env::var_os(name) {
            command.env(name, value);
        }
    }
    command.env("PYTHONDONTWRITEBYTECODE", "1");
    for (name, value) in &driver.env {
        command.env(name, value);
    }
    let output = command
        .stdin(Stdio::null())
        .output()
        .map_err(|error| format!("cannot run {}: {error}", driver.program.display()))?;
    if output.status.success() {
        return Ok(());
    }
    let stderr = String::from_utf8_lossy(&output.stderr);
    let reason = stderr
        .lines()
        .rev()
        .find(|line| !line.trim().is_empty())
        .unwrap_or("no error output");
    Err(format!(
        "the Python driver cannot import its dependencies with {}: {reason}; install the packages of \
         parity/requirements.txt",
        driver.program.display()
    ))
}

fn build(root: &Path) -> Result<(PathBuf, PathBuf), String> {
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| OsString::from("cargo"));
    let output = Command::new(cargo)
        .current_dir(root)
        .args([
            "build",
            "--package",
            "fake-claude",
            "--package",
            "parity-driver",
            "--message-format=json",
        ])
        .stderr(Stdio::inherit())
        .output()
        .map_err(|error| format!("cannot run cargo: {error}"))?;
    if !output.status.success() {
        return Err("building fake-claude and parity-driver failed".to_owned());
    }
    let executable = |target: &str| {
        String::from_utf8_lossy(&output.stdout)
            .lines()
            .filter_map(|line| serde_json::from_str::<Value>(line).ok())
            .filter(|message| {
                message["reason"] == "compiler-artifact" && message["target"]["name"] == target
            })
            .find_map(|message| message["executable"].as_str().map(PathBuf::from))
            .ok_or_else(|| format!("cargo did not report the {target} executable"))
    };
    Ok((executable("fake-claude")?, executable("parity-driver")?))
}

enum Verdict {
    Match { known: usize },
    Differ(Vec<Reported>, bool),
    Unsupported { side: &'static str, item: String },
    Timeout { side: &'static str },
    Failed { side: &'static str, reason: String },
    StaleMark { reason: String },
}

/// A difference no entry explains, or, in a three-way judgment, one that
/// several entries explain (`entries` names them).
struct Reported {
    difference: Difference,
    entries: Vec<String>,
}

/// The verdict of a case and, for a case marked `typescript_unsupported`
/// in a three-way run, the reason the TypeScript side was skipped.
struct Judged {
    verdict: Verdict,
    skipped: Option<String>,
}

impl Judged {
    fn line(&self, name: &str) -> String {
        let mut line = String::new();
        let skipped = self
            .skipped
            .as_ref()
            .map(|reason| format!("typescript skipped: {reason}"));
        match &self.verdict {
            Verdict::Match { known } => {
                let notes: Vec<String> = (*known > 0)
                    .then(|| format!("{known} known differences"))
                    .into_iter()
                    .chain(skipped)
                    .collect();
                let _ = write!(line, "match       {name}");
                if !notes.is_empty() {
                    let _ = write!(line, " ({})", notes.join("; "));
                }
            }
            Verdict::Differ(differences, three_way) => {
                let _ = write!(line, "differ      {name}");
                if let Some(skipped) = skipped {
                    let _ = write!(line, " ({skipped})");
                }
                for reported in differences {
                    let difference = &reported.difference;
                    let _ = write!(
                        line,
                        "\n    {}: python={}",
                        difference.location,
                        show(difference.python.as_ref())
                    );
                    if *three_way {
                        let _ =
                            write!(line, " typescript={}", show(difference.typescript.as_ref()));
                    }
                    let _ = write!(line, " rust={}", show(difference.rust.as_ref()));
                    if !reported.entries.is_empty() {
                        let _ = write!(
                            line,
                            " (explained by {} entries, one expected: {})",
                            reported.entries.len(),
                            reported.entries.join(", ")
                        );
                    }
                }
            }
            Verdict::Unsupported { side, item } => {
                let _ = write!(line, "unsupported {name} ({side}: {item})");
            }
            Verdict::Timeout { side } => {
                let _ = write!(line, "timeout     {name} ({side} did not finish)");
            }
            Verdict::Failed { side, reason } => {
                let _ = write!(line, "failed      {name} ({side}: {reason})");
            }
            Verdict::StaleMark { reason } => {
                let _ = write!(
                    line,
                    "stale       {name} (typescript_unsupported \"{reason}\", but the TypeScript \
                     driver plays the case to the end: remove the mark)"
                );
            }
        }
        line
    }

    fn passed(&self) -> bool {
        matches!(self.verdict, Verdict::Match { .. })
    }
}

/// The drivers of a run, in the order they play a case.
struct Drivers {
    python: Driver,
    typescript: Option<Driver>,
    rust: Driver,
}

struct Corpus<'a> {
    cases: &'a [Case],
    drivers: Drivers,
    cli: PathBuf,
    ledger: &'a Ledger,
    timeout: Duration,
    /// Whether the whole corpus runs: a marked case is then played through
    /// the TypeScript driver too, to catch a stale mark.
    full: bool,
}

/// What one side produced for a case: the recording, the journal, and the
/// spellings of its working directory.
type Side = (compare::Recording, journal::Journal, Vec<String>);

fn side_outcome(verdict_side: &'static str, outcome: Outcome) -> Result<Side, Verdict> {
    match outcome {
        Outcome::Ran {
            recording,
            journal,
            work,
        } => Ok((recording, journal, work)),
        Outcome::Unsupported(item) => Err(Verdict::Unsupported {
            side: verdict_side,
            item,
        }),
        Outcome::Timeout => Err(Verdict::Timeout { side: verdict_side }),
        Outcome::Failed(reason) => Err(Verdict::Failed {
            side: verdict_side,
            reason,
        }),
    }
}

/// Every difference of a case, judged against the ledger: the differences
/// of Python and Rust, or, when `typescript` ran, the three-way
/// differences of `merge`. A difference no entry matches is reported; so
/// is, in a three-way judgment, one that several entries match. `used`
/// collects the entries that matched.
fn judge(
    case: &Case,
    sides: (&Side, Option<&Side>, &Side),
    cli: &Path,
    ledger: &Ledger,
    used: &mut BTreeSet<String>,
) -> Verdict {
    let (python, typescript, rust) = sides;
    let cli = vec![cli.to_string_lossy().into_owned()];
    let normalizer = |side: &Side| Normalizer::new(&side.2, &cli);
    let (python_normalizer, rust_normalizer) = (normalizer(python), normalizer(rust));
    let mut differences = compare::compare(
        (&python.0, &python_normalizer),
        (&rust.0, &rust_normalizer),
        &case.unordered,
    );
    differences.extend(journal::compare(
        (&python.1, &python_normalizer),
        (&rust.1, &rust_normalizer),
    ));
    let three_way = typescript.is_some();
    if let Some(typescript) = typescript {
        let typescript_normalizer = normalizer(typescript).typescript();
        let with_typescript = |side: &Side, side_normalizer: &Normalizer| {
            let mut found = compare::compare(
                (&side.0, side_normalizer),
                (&typescript.0, &typescript_normalizer),
                &case.unordered,
            );
            found.extend(journal::compare_raw(
                (&side.1, side_normalizer),
                (&typescript.1, &typescript_normalizer),
            ));
            found
        };
        let python_typescript = with_typescript(python, &python_normalizer);
        let rust_typescript = with_typescript(rust, &rust_normalizer);
        differences = merge::merge(&differences, &python_typescript, &rust_typescript);
    }
    let mut reported = Vec::new();
    let mut known = 0;
    for difference in differences {
        let matching: Vec<String> = ledger
            .entries
            .iter()
            .filter(|entry| entry.matches(&case.name, &difference, three_way))
            .map(ledger::Entry::key)
            .collect();
        used.extend(matching.iter().cloned());
        if matching.is_empty() {
            reported.push(Reported {
                difference,
                entries: Vec::new(),
            });
        } else if three_way && matching.len() > 1 {
            reported.push(Reported {
                difference,
                entries: matching,
            });
        } else {
            known += 1;
        }
    }
    if reported.is_empty() {
        Verdict::Match { known }
    } else {
        Verdict::Differ(reported, three_way)
    }
}

impl Corpus<'_> {
    fn run_side(&self, driver: &Driver, case: &Case, directory: &Path) -> Result<Side, Verdict> {
        let side_directory = directory.join(&case.name).join(driver.side);
        if let Err(error) = std::fs::create_dir_all(&side_directory) {
            return Err(Verdict::Failed {
                side: driver.side,
                reason: format!("cannot create {}: {error}", side_directory.display()),
            });
        }
        side_outcome(
            driver.side,
            runner::run(driver, case, &self.cli, &side_directory, self.timeout),
        )
    }

    fn run_case(&self, case: &Case, directory: &Path, used: &mut BTreeSet<String>) -> Judged {
        let judged = |verdict| Judged {
            verdict,
            skipped: None,
        };
        let python = match self.run_side(&self.drivers.python, case, directory) {
            Ok(side) => side,
            Err(verdict) => return judged(verdict),
        };
        let mut skipped = None;
        let mut typescript = None;
        if let Some(driver) = &self.drivers.typescript {
            match &case.typescript_unsupported {
                Some(reason) => {
                    if self.full && self.run_side(driver, case, directory).is_ok() {
                        return judged(Verdict::StaleMark {
                            reason: reason.clone(),
                        });
                    }
                    skipped = Some(reason.clone());
                }
                None => match self.run_side(driver, case, directory) {
                    Ok(side) => typescript = Some(side),
                    Err(verdict) => return judged(verdict),
                },
            }
        }
        let rust = match self.run_side(&self.drivers.rust, case, directory) {
            Ok(side) => side,
            Err(verdict) => return judged(verdict),
        };
        Judged {
            verdict: judge(
                case,
                (&python, typescript.as_ref(), &rust),
                &self.cli,
                self.ledger,
                used,
            ),
            skipped,
        }
    }

    fn run(&self, directory: &Path) -> (Vec<(String, Judged)>, BTreeSet<String>) {
        let mut used = BTreeSet::new();
        let verdicts = self
            .cases
            .iter()
            .map(|case| (case.name.clone(), self.run_case(case, directory, &mut used)))
            .collect();
        (verdicts, used)
    }
}

fn prepare_directory(root: &Path) -> Result<PathBuf, String> {
    let directory = root.join("target").join("parity-diff");
    if directory.exists() {
        std::fs::remove_dir_all(&directory)
            .map_err(|error| format!("cannot clear {}: {error}", directory.display()))?;
    }
    std::fs::create_dir_all(&directory)
        .map_err(|error| format!("cannot create {}: {error}", directory.display()))?;
    Ok(directory)
}

fn load_cases(settings: &Settings) -> Result<Vec<Case>, String> {
    let all = case::load_all(
        &settings.parity.join("cases"),
        &settings.parity.join("scenarios"),
        &settings.parity.join("case.schema.json"),
    )?;
    for name in &settings.cases {
        if !all.iter().any(|case| &case.name == name) {
            return Err(format!(
                "no case named {name} in {}",
                settings.parity.join("cases").display()
            ));
        }
    }
    let cases: Vec<Case> = all
        .into_iter()
        .filter(|case| settings.cases.is_empty() || settings.cases.contains(&case.name))
        .collect();
    if cases.is_empty() {
        return Err(format!(
            "no case in {}",
            settings.parity.join("cases").display()
        ));
    }
    Ok(cases)
}

/// The TypeScript driver: Node, by the path of its own executable, running
/// `parity/drivers/ts_driver.mjs` on the SDK `parity-fetch` installs into
/// `target/parity-typescript` (installed first when it is missing). Fails,
/// naming Node, when Node does not run or is older than the SDK requires.
fn typescript_driver(settings: &Settings) -> Result<Driver, String> {
    let node = typescript::node_program(settings.node.as_deref());
    let drivers = settings.parity.join("drivers");
    let into = settings.root.join("target").join("parity-typescript");
    let installed = typescript::fetch(&drivers, &into, &node, &typescript::npm_program())?;
    Ok(Driver {
        side: "typescript",
        program: typescript::node_executable(&node)?,
        arguments: vec![
            drivers.join("ts_driver.mjs").into_os_string(),
            OsString::from("--modules"),
            installed.join("node_modules").into_os_string(),
        ],
        env: Vec::new(),
    })
}

/// The two drivers, Python then Rust, and the `fake-claude` binary, built.
fn drivers(settings: &Settings) -> Result<([Driver; 2], PathBuf), String> {
    let python = python_driver(settings, find_python(settings)?);
    check_python_imports(&python)?;
    let (cli, rust_program) = build(&settings.root)?;
    let rust = Driver {
        side: "rust",
        program: rust_program,
        arguments: Vec::new(),
        env: Vec::new(),
    };
    Ok(([python, rust], cli))
}

/// The line of each entry a full run left unused: every entry in a run
/// with TypeScript, and in a run without it every entry but those whose
/// Python and Rust values agree, which only a three-way difference can
/// match.
fn stale_entries(ledger: &Ledger, used: &BTreeSet<String>, typescript: bool) -> Vec<String> {
    ledger
        .entries
        .iter()
        .filter(|entry| !used.contains(&entry.key()) && (typescript || !entry.needs_typescript()))
        .map(|entry| {
            format!(
                "stale       {}.{}: {} matched no difference ({}: {})",
                entry.table, entry.id, entry.location, entry.category, entry.reason
            )
        })
        .collect()
}

fn run_corpus(settings: &Settings) -> Result<bool, String> {
    let ledger = ledger::load(
        &settings.parity.join("differences.toml"),
        &settings.upstream,
        &settings.root,
    )?;
    let cases = load_cases(settings)?;
    let typescript = settings
        .typescript
        .then(|| typescript_driver(settings))
        .transpose()?;
    let ([python, rust], cli) = drivers(settings)?;
    let corpus = Corpus {
        cases: &cases,
        drivers: Drivers {
            python,
            typescript,
            rust,
        },
        cli,
        ledger: &ledger,
        timeout: settings.timeout,
        full: settings.cases.is_empty(),
    };

    let directory = prepare_directory(&settings.root)?;
    let mut passed = true;
    let mut first: Option<Vec<String>> = None;
    for round in 1..=settings.repeat {
        let round_directory = directory.join(format!("run-{round}"));
        let (verdicts, used) = corpus.run(&round_directory);
        let lines: Vec<String> = verdicts
            .iter()
            .map(|(name, judged)| judged.line(name))
            .collect();
        if round == 1 || verdicts.iter().any(|(_, verdict)| !verdict.passed()) {
            for line in &lines {
                println!("{line}");
            }
        }
        passed &= verdicts.iter().all(|(_, verdict)| verdict.passed());
        if settings.cases.is_empty() {
            for line in stale_entries(&ledger, &used, settings.typescript) {
                println!("{line}");
                passed = false;
            }
        }
        match &first {
            None => first = Some(lines),
            Some(expected) if *expected != lines => {
                println!("run {round} gave results that differ from run 1");
                passed = false;
            }
            Some(_) => {}
        }
    }
    let total = cases.len();
    if settings.typescript {
        println!(
            "{total} cases, {} runs each, played by Python, TypeScript {} and Rust; recordings in {}",
            settings.repeat,
            typescript::TS_SDK_VERSION,
            directory.display()
        );
    } else {
        println!(
            "{total} cases, {} runs each; recordings in {}",
            settings.repeat,
            directory.display()
        );
    }
    Ok(passed)
}

fn run_coverage(settings: &Settings) -> Result<bool, String> {
    // Fail on the static check first: it needs no run.
    let measure = coverage::measure(&settings.upstream, &settings.parity)?;
    if !measure.report.problems.is_empty() {
        return coverage::run(
            &settings.upstream,
            &settings.parity,
            &observe::Observed::default(),
        );
    }
    println!("typescript: not measured; --coverage plays the Python and Rust drivers only");
    let cases = load_cases(settings)?;
    let (drivers, cli) = drivers(settings)?;
    let directory = prepare_directory(&settings.root)?.join("coverage");
    let observed = observe::measure(&cases, &drivers, &cli, &directory, settings.timeout);
    coverage::run(&settings.upstream, &settings.parity, &observed)
}

/// Runs `cargo xtask parity-diff`.
pub fn run(arguments: &[String]) -> ExitCode {
    let settings = match parse(arguments) {
        Ok(settings) => settings,
        Err(error) => {
            eprintln!("parity-diff: {error}");
            return ExitCode::from(2);
        }
    };
    let result = check_submodule(&settings.upstream).and_then(|()| {
        if settings.check_requirements {
            let python = requirements::run(
                &settings.upstream,
                &settings.parity.join("requirements.txt"),
            )?;
            let typescript = typescript::check_zod_peer(&settings.parity.join("drivers"))?;
            Ok(python && typescript)
        } else if settings.coverage {
            run_coverage(&settings)
        } else {
            run_corpus(&settings)
        }
    });
    match result {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(error) => {
            eprintln!("parity-diff: {error}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
#[cfg(unix)]
mod tests {
    use super::*;

    const REASON: &str = "No TypeScript option bounds the size of a stdout message.";

    /// A corpus of one case, `default`, played by stand-in drivers: shell
    /// scripts that write the record `fake-claude` would write, with
    /// `--model <value>` on the command line, and an empty journal.
    struct Bench {
        directory: tempfile::TempDir,
    }

    impl Bench {
        fn new(marked: bool) -> Self {
            let directory = tempfile::tempdir().unwrap();
            let cases = directory.path().join("cases");
            std::fs::create_dir_all(&cases).unwrap();
            std::fs::create_dir_all(directory.path().join("scenarios")).unwrap();
            let mut case = serde_json::json!({"name": "default", "scenario": {}, "prompt": "hi"});
            if marked {
                case["typescript_unsupported"] = Value::String(REASON.to_owned());
            }
            std::fs::write(cases.join("default.json"), case.to_string()).unwrap();
            Self { directory }
        }

        fn path(&self, name: &str) -> PathBuf {
            self.directory.path().join(name)
        }

        fn driver(&self, side: &'static str, body: &str) -> Driver {
            let script = self.path(&format!("{side}.sh"));
            let order = self.path("order.txt");
            std::fs::write(
                &script,
                format!("printf '%s\\n' {side} >> '{}'\n{body}", order.display()),
            )
            .unwrap();
            Driver {
                side,
                program: PathBuf::from("/bin/sh"),
                arguments: vec![script.into_os_string()],
                env: Vec::new(),
            }
        }

        fn playing(&self, side: &'static str, model: &str) -> Driver {
            let record = serde_json::json!({
                "record": "spawn", "pid": 1, "args": ["--model", model], "env": {}, "cwd": null
            });
            self.driver(
                side,
                &format!(
                    "printf '%s\\n' '{record}' > \"$FAKE_CLAUDE_RECORD\"\n: > \"$PARITY_JOURNAL\"\n"
                ),
            )
        }

        fn refusing(&self, side: &'static str) -> Driver {
            self.driver(side, "echo 'option max_buffer_size' >&2\nexit 3\n")
        }

        /// Plays the corpus once; returns the line of the case, whether it
        /// passed, and the stale lines of a run with `--typescript` when
        /// the TypeScript driver is set, without it otherwise.
        fn run(&self, drivers: Drivers, ledger: &str, full: bool) -> (String, bool, Vec<String>) {
            let cases = case::load_all(
                &self.path("cases"),
                &self.path("scenarios"),
                &Path::new(env!("CARGO_MANIFEST_DIR")).join("../parity/case.schema.json"),
            )
            .unwrap();
            let ledger = ledger::parse(ledger, self.directory.path()).unwrap();
            let typescript = drivers.typescript.is_some();
            let corpus = Corpus {
                cases: &cases,
                drivers,
                cli: PathBuf::from("/bin/fake-claude"),
                ledger: &ledger,
                timeout: Duration::from_secs(20),
                full,
            };
            let (verdicts, used) = corpus.run(&self.path("run-1"));
            let (name, judged) = &verdicts[0];
            (
                judged.line(name),
                judged.passed(),
                stale_entries(&ledger, &used, typescript),
            )
        }

        fn order(&self) -> String {
            std::fs::read_to_string(self.path("order.txt")).unwrap_or_default()
        }
    }

    fn entry(id: &str, category: &str, values: &str) -> String {
        format!(
            "[wire.{id}]\ncase = \"default\"\nlocation = \"arg --model\"\n{values}\ncategory = \"{category}\"\nreason = \"r\"\nrows = [\"D25\"]\n"
        )
    }

    #[test]
    fn three_drivers_play_a_case_in_order_and_a_location_only_typescript_changes_differs() {
        let bench = Bench::new(false);
        let drivers = Drivers {
            python: bench.playing("python", "a"),
            typescript: Some(bench.playing("typescript", "b")),
            rust: bench.playing("rust", "a"),
        };
        let (line, passed, stale) = bench.run(drivers, "", true);
        assert_eq!(
            line,
            "differ      default\n    arg --model: python=\"a\" typescript=\"b\" rust=\"a\""
        );
        assert!(!passed);
        assert!(stale.is_empty(), "{stale:?}");
        assert_eq!(bench.order(), "python\ntypescript\nrust\n");
        for side in ["python", "typescript", "rust"] {
            let directory = bench.path("run-1").join("default").join(side);
            assert!(
                directory.join("record.jsonl").is_file(),
                "{}",
                directory.display()
            );
        }
    }

    #[test]
    fn a_typescript_differs_entry_matches_on_three_values_and_one_whose_typescript_value_no_run_produces_is_stale()
     {
        let bench = Bench::new(false);
        let drivers = || Drivers {
            python: bench.playing("python", "a"),
            typescript: Some(bench.playing("typescript", "b")),
            rust: bench.playing("rust", "a"),
        };
        let explained = entry(
            "model",
            "typescript-differs",
            "python = '\"a\"'\nrust = '\"a\"'\ntypescript = '\"b\"'",
        );
        let (line, passed, stale) = bench.run(drivers(), &explained, true);
        assert_eq!(line, "match       default (1 known differences)");
        assert!(passed);
        assert!(stale.is_empty(), "{stale:?}");

        let wrong = explained.replace("typescript = '\"b\"'", "typescript = '\"c\"'");
        let (line, passed, stale) = bench.run(drivers(), &wrong, true);
        assert!(line.starts_with("differ      default\n"), "{line}");
        assert!(!passed);
        assert_eq!(
            stale,
            ["stale       wire.model: arg --model matched no difference (typescript-differs: r)"]
        );
    }

    #[test]
    fn without_typescript_two_drivers_print_two_values_and_typescript_only_entries_are_not_judged()
    {
        let bench = Bench::new(false);
        let drivers = Drivers {
            python: bench.playing("python", "a"),
            typescript: None,
            rust: bench.playing("rust", "b"),
        };
        let ledger = entry(
            "model",
            "typescript-differs",
            "python = '\"x\"'\nrust = '\"x\"'\ntypescript = '\"y\"'",
        );
        let (line, passed, stale) = bench.run(drivers, &ledger, true);
        assert_eq!(
            line,
            "differ      default\n    arg --model: python=\"a\" rust=\"b\""
        );
        assert!(!passed);
        assert!(stale.is_empty(), "{stale:?}");
        assert_eq!(bench.order(), "python\nrust\n");
    }

    #[test]
    fn a_marked_case_is_judged_on_python_and_rust_and_a_mark_typescript_no_longer_needs_is_stale() {
        let bench = Bench::new(true);
        let ledger = entry(
            "model",
            "deliberate",
            "python = '\"a\"'\nrust = '\"b\"'\ntypescript = '\"never\"'",
        );
        let refused = Drivers {
            python: bench.playing("python", "a"),
            typescript: Some(bench.refusing("typescript")),
            rust: bench.playing("rust", "b"),
        };
        let (line, passed, stale) = bench.run(refused, &ledger, true);
        assert_eq!(
            line,
            format!("match       default (1 known differences; typescript skipped: {REASON})")
        );
        assert!(passed);
        assert!(stale.is_empty(), "{stale:?}");

        let played = || Drivers {
            python: bench.playing("python", "a"),
            typescript: Some(bench.playing("typescript", "a")),
            rust: bench.playing("rust", "b"),
        };
        let (line, passed, _) = bench.run(played(), &ledger, true);
        assert_eq!(
            line,
            format!(
                "stale       default (typescript_unsupported \"{REASON}\", but the TypeScript \
                 driver plays the case to the end: remove the mark)"
            )
        );
        assert!(!passed);

        let (line, passed, _) = bench.run(played(), &ledger, false);
        assert_eq!(
            line,
            format!("match       default (1 known differences; typescript skipped: {REASON})")
        );
        assert!(passed);
    }

    #[test]
    fn an_unmarked_case_the_typescript_driver_cannot_play_is_unsupported() {
        let bench = Bench::new(false);
        let drivers = Drivers {
            python: bench.playing("python", "a"),
            typescript: Some(bench.refusing("typescript")),
            rust: bench.playing("rust", "a"),
        };
        let (line, passed, _) = bench.run(drivers, "", true);
        assert_eq!(
            line,
            "unsupported default (typescript: option max_buffer_size)"
        );
        assert!(!passed);
        assert_eq!(bench.order(), "python\ntypescript\n");
    }
}
