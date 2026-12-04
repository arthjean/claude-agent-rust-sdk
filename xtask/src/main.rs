//! Maintenance tasks for the workspace, run as `cargo xtask <command>`.

mod differential;
mod gates;
mod package;
mod parity;
mod release;
mod semver;

use std::process::ExitCode;

const USAGE: &str = "\
usage: cargo xtask <command>

  gates                 run the format, lint, example build, test, and
                        documentation checks
  package-check         package both published crates with the lockfile, let
                        cargo build each archive, and fail on a file outside
                        the allowed set, a missing license file, a missing
                        manifest field, or an archive over 1 MiB
  parity-check          fail when a ledger misses an upstream export or test,
                        or names a Rust path that does not exist
                        (--deny-pending also fails on pending entries)
  parity-score          print the share of the rows of parity/behaviors.toml
                        that are aligned, per area, in total, and for the
                        TypeScript-only features (--deny-gaps fails while a
                        gap remains, naming each row and its story)
  parity-report         print the share of upstream exports and tests
                        implemented, adapted, excluded, and pending
  parity-tests          print the Rust test paths parity/tests.toml may name
  migration-table       regenerate the table of docs/migration.md from
                        parity/surface.toml (--check only compares)
  parity-page           regenerate the measured region of docs/parity.md
                        from the ledgers and the cases (--check only
                        compares)
  upstream-diff <tag>   list what upstream changed between the pinned commit
                        and <tag>, and whether only versions moved
                        (verdict: cli-only) or the change needs a port
                        (verdict: needs-port)
  upstream-sync <tag>   move the upstream pin to <tag> and every copy of the
                        pinned SDK version and commit; print the verdict
                        (refused when <tag> bundles a CLI newer than
                        CLI_VERSION)
  cli-sync <2.1.N>      move the tested CLI (CLI_VERSION and its copies) and
                        the TypeScript SDK 0.3.N that bundles it
                        (TS_SDK_VERSION, parity/drivers and its lockfile,
                        refreshed by npm without install scripts)
  release prepare <patch|minor|X.Y.Z[-pre]>
                        move the crate version everywhere, regenerate the
                        generated pages, and turn `## Unreleased` of
                        CHANGELOG.md into the new section (--dry-run only
                        prints the plan); commits nothing
  release tag           run the gates and the package check, then create the
                        commit `chore: release v<version>` and the tag
                        v<version> (--no-gates skips the gates); pushes
                        nothing
  changelog-section <version>
                        print the CHANGELOG.md section of <version>
  semver-check          compare the public API of the library with its
                        newest release on crates.io through the pinned
                        cargo-semver-checks, and fail on a break the
                        workspace version does not allow (--features a,b
                        names the features; by default every feature but
                        `default` and `testing`)
  parity-diff [cases]   play every case of parity/cases through both SDKs
                        against fake-claude and fail on any difference not
                        in parity/differences.toml, in what the CLI receives
                        or in what the application observes (--typescript
                        plays each case through the TypeScript SDK too,
                        Python then TypeScript then Rust, and requires
                        every difference to match its three values;
                        --node <path> or PARITY_NODE names Node; --coverage
                        lists the option fields the cases set and those
                        whose effect they observe, through Python and Rust
                        only; --check-requirements
                        checks parity/requirements.txt against upstream
                        and the locked zod against the TypeScript SDK's
                        peer range)
  parity-fetch          install the TypeScript SDK pinned by
                        parity/drivers/package-lock.json into
                        target/parity-typescript with `npm ci` (integrity
                        checked, no install scripts, no optional or peer
                        packages); --node <path> or PARITY_NODE names Node,
                        PARITY_NPM names npm
  e2e [test arguments]  run the end-to-end suite against the real CLI";

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let rest = arguments.get(1..).unwrap_or_default();
    match arguments.first().map(String::as_str) {
        Some("gates") => gates::run(),
        Some("package-check") => package::run(rest),
        Some("parity-check") => parity::run_check(rest),
        Some("parity-score") => parity::run_score(rest),
        Some("parity-report") => parity::run_report(rest),
        Some("parity-tests") => parity::run_tests(rest),
        Some("migration-table") => parity::run_migration(rest),
        Some("parity-page") => parity::run_page(rest),
        Some("upstream-diff") => parity::run_diff(rest),
        Some("upstream-sync") => release::run_sync(rest),
        Some("cli-sync") => release::run_cli_sync(rest),
        Some("release") => release::run(rest),
        Some("changelog-section") => release::run_section(rest),
        Some("semver-check") => semver::run(rest),
        Some("parity-diff") => differential::run(rest),
        Some("parity-fetch") => differential::typescript::run_fetch(rest),
        Some("e2e") => gates::run_e2e(rest),
        _ => {
            eprintln!("{USAGE}");
            ExitCode::from(2)
        }
    }
}
