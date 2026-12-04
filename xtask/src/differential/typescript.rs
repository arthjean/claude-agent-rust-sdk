//! The TypeScript SDK the differential harness drives, and
//! `cargo xtask parity-fetch`, which installs it.
//!
//! `parity/drivers/package.json` requires `@anthropic-ai/claude-agent-sdk`
//! at exactly [`TS_SDK_VERSION`] and `zod` at one exact version, and
//! `parity/drivers/package-lock.json` gives each a `resolved` URL and an
//! `integrity` hash. `parity-fetch` installs them into
//! `target/parity-typescript/` with `npm ci`, which checks every tarball
//! against its hash, with install scripts disabled, without the optional
//! platform packages that carry the CLI binary, and without the peer
//! dependencies the driver does not import. It never runs `npm install`
//! and never rewrites the lockfile; only `cargo xtask cli-sync` refreshes it.
//!
//! The TypeScript release `0.3.N` bundles the CLI `2.1.N`: that CLI is the
//! reference CLI of the parity rule ([`reference_cli`]), and it is the CLI
//! the crate is tested against (`CLI_VERSION`): `cargo xtask cli-sync`
//! moves both.
//!
//! Options of `parity-fetch`: `--node <path>` (default: `PARITY_NODE`, then
//! `node`), `--parity <path>`, `--into <directory>`. `PARITY_NPM` names npm
//! (default `npm`, `npm.cmd` on Windows).

use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};

use serde_json::Value;

/// The version of `@anthropic-ai/claude-agent-sdk` the harness drives.
pub const TS_SDK_VERSION: &str = "0.3.335";
/// The npm name of the TypeScript SDK.
pub const SDK_PACKAGE: &str = "@anthropic-ai/claude-agent-sdk";
/// The schema library the driver imports itself.
pub const ZOD_PACKAGE: &str = "zod";
const STAMP: &str = ".installed-lock";

/// The reference CLI of a TypeScript SDK version: `0.3.N` bundles `2.1.N`.
pub fn reference_cli(ts_version: &str) -> Option<String> {
    let patch = ts_version.strip_prefix("0.3.")?;
    (!patch.is_empty() && patch.bytes().all(|byte| byte.is_ascii_digit()))
        .then(|| format!("2.1.{patch}"))
}

fn read_json(path: &Path) -> Result<Value, String> {
    let text = std::fs::read_to_string(path)
        .map_err(|error| format!("cannot read {}: {error}", path.display()))?;
    serde_json::from_str(&text).map_err(|error| format!("{} is not JSON: {error}", path.display()))
}

/// The exact version `package.json` of `drivers` requires for `package`.
pub fn required(drivers: &Path, package: &str) -> Result<String, String> {
    let manifest = read_json(&drivers.join("package.json"))?;
    manifest["dependencies"][package]
        .as_str()
        .map(str::to_owned)
        .ok_or_else(|| format!("parity/drivers/package.json requires no {package}"))
}

/// The reference CLI derived from the SDK version `parity/drivers/package.json`
/// requires.
#[cfg(test)]
pub fn reference_cli_of(drivers: &Path) -> Result<String, String> {
    let version = required(drivers, SDK_PACKAGE)?;
    reference_cli(&version).ok_or_else(|| format!("{SDK_PACKAGE} {version} is not a 0.3.N release"))
}

/// The pins of the drivers' manifest and lockfile.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pins {
    /// The SDK version the lockfile holds.
    pub sdk: String,
    /// The zod version the lockfile holds.
    pub zod: String,
    /// The SDK's `engines.node`, as the lockfile records it.
    pub engines_node: String,
    /// The SDK's `peerDependencies.zod`, as the lockfile records it.
    pub zod_peer: String,
}

fn exact(version: &str) -> bool {
    !version.is_empty()
        && version
            .split('.')
            .all(|part| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit()))
}

/// Reads the pins and checks that the constant, the manifest and the
/// lockfile name the same SDK version, that both packages are pinned
/// exactly, and that each locked package has a `resolved` URL and an
/// `integrity` hash.
pub fn pins(drivers: &Path, expected_sdk: &str) -> Result<Pins, String> {
    let lock = read_json(&drivers.join("package-lock.json"))?;
    let mut locked = Vec::new();
    for package in [SDK_PACKAGE, ZOD_PACKAGE] {
        let wanted = required(drivers, package)?;
        if !exact(&wanted) {
            return Err(format!(
                "parity/drivers/package.json requires {package} as `{wanted}`, not one exact version"
            ));
        }
        let entry = &lock["packages"][format!("node_modules/{package}")];
        let version = entry["version"].as_str().unwrap_or_default();
        if version != wanted {
            return Err(format!(
                "parity/drivers/package-lock.json holds {package} {version}, but package.json requires {wanted}; regenerate the lockfile"
            ));
        }
        for key in ["resolved", "integrity"] {
            if entry[key].as_str().is_none_or(str::is_empty) {
                return Err(format!(
                    "parity/drivers/package-lock.json gives {package} no `{key}`"
                ));
            }
        }
        locked.push(version.to_owned());
    }
    if locked[0] != expected_sdk {
        return Err(format!(
            "TS_SDK_VERSION is {expected_sdk}, but parity/drivers names {SDK_PACKAGE} {}",
            locked[0]
        ));
    }
    let sdk = &lock["packages"][format!("node_modules/{SDK_PACKAGE}")];
    Ok(Pins {
        sdk: locked[0].clone(),
        zod: locked[1].clone(),
        engines_node: sdk["engines"]["node"].as_str().unwrap_or(">=0").to_owned(),
        zod_peer: sdk["peerDependencies"][ZOD_PACKAGE]
            .as_str()
            .unwrap_or("*")
            .to_owned(),
    })
}

fn release(version: &str) -> Vec<u64> {
    version
        .trim()
        .trim_start_matches('v')
        .split('.')
        .map_while(|part| {
            let digits: String = part.chars().take_while(char::is_ascii_digit).collect();
            digits.parse().ok()
        })
        .collect()
}

fn padded(parts: &[u64]) -> [u64; 3] {
    let mut out = [0; 3];
    for (slot, part) in out.iter_mut().zip(parts) {
        *slot = *part;
    }
    out
}

/// Whether `version` satisfies an npm range made of the forms the pins
/// use: `>=X.Y.Z`, `^X.Y.Z`, `~X.Y.Z`, `X.Y.Z`, `*`, and several of them
/// joined by spaces (all must hold).
pub fn satisfies(version: &str, range: &str) -> Result<bool, String> {
    let have = padded(&release(version));
    for part in range.split_whitespace() {
        if part == "*" {
            continue;
        }
        let (operator, bound) = part
            .find(|character: char| character.is_ascii_digit())
            .map(|index| part.split_at(index))
            .ok_or_else(|| format!("cannot read the range `{range}`"))?;
        let low = padded(&release(bound));
        let holds = match operator {
            ">=" => have >= low,
            ">" => have > low,
            "<=" => have <= low,
            "<" => have < low,
            "" | "=" => have == low,
            "^" => {
                let high = match low {
                    [0, 0, patch] => [0, 0, patch + 1],
                    [0, minor, _] => [0, minor + 1, 0],
                    [major, _, _] => [major + 1, 0, 0],
                };
                have >= low && have < high
            }
            "~" => have >= low && have < [low[0], low[1] + 1, 0],
            other => return Err(format!("unsupported operator `{other}` in `{range}`")),
        };
        if !holds {
            return Ok(false);
        }
    }
    Ok(true)
}

/// For `parity-diff --check-requirements`: the locked zod is inside the
/// SDK's `peerDependencies.zod` range.
pub fn check_zod_peer(drivers: &Path) -> Result<bool, String> {
    let pins = pins(drivers, TS_SDK_VERSION)?;
    if satisfies(&pins.zod, &pins.zod_peer)? {
        println!(
            "parity/drivers: zod {} is inside {SDK_PACKAGE} {}'s peer range {}",
            pins.zod, pins.sdk, pins.zod_peer
        );
        Ok(true)
    } else {
        println!(
            "parity/drivers: zod {} is outside the peer range {} of {SDK_PACKAGE} {}",
            pins.zod, pins.zod_peer, pins.sdk
        );
        Ok(false)
    }
}

fn version_of(program: &Path) -> Option<String> {
    let output = Command::new(program)
        .arg("--version")
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .ok()?;
    output.status.success().then(|| {
        String::from_utf8_lossy(&output.stdout)
            .trim()
            .trim_start_matches('v')
            .to_owned()
    })
}

/// Node from `--node`, then `PARITY_NODE`, then `node`.
pub fn node_program(explicit: Option<&Path>) -> PathBuf {
    explicit.map_or_else(
        || std::env::var_os("PARITY_NODE").map_or_else(|| PathBuf::from("node"), PathBuf::from),
        Path::to_path_buf,
    )
}

/// npm from `PARITY_NPM`, then `npm`.
pub fn npm_program() -> PathBuf {
    std::env::var_os("PARITY_NPM").map_or_else(
        || PathBuf::from(if cfg!(windows) { "npm.cmd" } else { "npm" }),
        PathBuf::from,
    )
}

/// The Node binary itself (`process.execPath`), so that a version
/// manager's shim, which reads its own configuration and adds variables of
/// its own, is not between the harness and Node.
pub fn node_executable(node: &Path) -> Result<PathBuf, String> {
    let output = Command::new(node)
        .args(["-p", "process.execPath"])
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .map_err(|error| format!("Node not found: cannot run {}: {error}", node.display()))?;
    let path = String::from_utf8_lossy(&output.stdout).trim().to_owned();
    if !output.status.success() || path.is_empty() {
        return Err(format!(
            "Node not found: {} does not print its executable path",
            node.display()
        ));
    }
    Ok(PathBuf::from(path))
}

/// Checks that Node satisfies the locked package's `engines.node`.
pub fn check_node(node: &Path, engines: &str) -> Result<(), String> {
    match version_of(node) {
        Some(version) if satisfies(&version, engines)? => Ok(()),
        Some(version) => Err(format!(
            "Node {version} at {} is older than the {engines} the TypeScript SDK requires",
            node.display()
        )),
        None => Err(format!(
            "Node not found: {} does not run; the TypeScript SDK needs Node {engines} (set --node or PARITY_NODE)",
            node.display()
        )),
    }
}

fn installed_problem(into: &Path, pins: &Pins) -> Option<String> {
    let modules = into.join("node_modules");
    let mut names = Vec::new();
    for entry in std::fs::read_dir(&modules).ok()?.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with('.') {
            continue;
        }
        if name.starts_with('@') {
            for inner in std::fs::read_dir(entry.path()).ok()?.flatten() {
                names.push(format!("{name}/{}", inner.file_name().to_string_lossy()));
            }
        } else {
            names.push(name);
        }
    }
    names.sort();
    if names != [SDK_PACKAGE, ZOD_PACKAGE] {
        return Some(format!(
            "{} holds {names:?}, not exactly {SDK_PACKAGE} and {ZOD_PACKAGE}",
            modules.display()
        ));
    }
    let manifest = match read_json(&modules.join(SDK_PACKAGE).join("package.json")) {
        Ok(manifest) => manifest,
        Err(error) => return Some(error),
    };
    let version = manifest["version"].as_str().unwrap_or_default();
    if version != pins.sdk {
        return Some(format!(
            "the installed {SDK_PACKAGE} is {version}, not TS_SDK_VERSION {}",
            pins.sdk
        ));
    }
    let bundled = manifest["claudeCodeVersion"].as_str().unwrap_or_default();
    let expected = reference_cli(&pins.sdk).unwrap_or_default();
    if bundled != expected {
        return Some(format!(
            "the installed {SDK_PACKAGE} bundles CLI {bundled}, not {expected}"
        ));
    }
    None
}

/// Installs the locked packages into `into`, unless the tree there was
/// installed from the same lockfile and still holds them. Returns the
/// directory holding `node_modules`.
pub fn fetch(drivers: &Path, into: &Path, node: &Path, npm: &Path) -> Result<PathBuf, String> {
    let pins = pins(drivers, TS_SDK_VERSION)?;
    check_node(node, &pins.engines_node)?;
    if version_of(npm).is_none() {
        return Err(format!(
            "npm not found: {} does not run (set PARITY_NPM); the TypeScript SDK needs Node {}",
            npm.display(),
            pins.engines_node
        ));
    }
    let lock = std::fs::read_to_string(drivers.join("package-lock.json"))
        .map_err(|error| format!("cannot read the lockfile: {error}"))?;
    let stamp = into.join(STAMP);
    if std::fs::read_to_string(&stamp).is_ok_and(|text| text == lock)
        && installed_problem(into, &pins).is_none()
    {
        println!(
            "parity-fetch: {SDK_PACKAGE} {} is installed in {}",
            pins.sdk,
            into.display()
        );
        return Ok(into.to_path_buf());
    }
    let _ = std::fs::remove_file(&stamp);
    let _ = std::fs::remove_dir_all(into.join("node_modules"));
    std::fs::create_dir_all(into)
        .map_err(|error| format!("cannot create {}: {error}", into.display()))?;
    for file in ["package.json", "package-lock.json"] {
        std::fs::copy(drivers.join(file), into.join(file))
            .map_err(|error| format!("cannot copy {file} into {}: {error}", into.display()))?;
    }
    let status = Command::new(npm)
        .current_dir(into)
        .args([
            "ci",
            "--ignore-scripts",
            "--omit=optional",
            "--legacy-peer-deps",
            "--no-audit",
            "--no-fund",
        ])
        .stdin(Stdio::null())
        .status()
        .map_err(|error| format!("cannot run {}: {error}", npm.display()))?;
    if !status.success() {
        let _ = std::fs::remove_dir_all(into.join("node_modules"));
        return Err(format!(
            "`npm ci` failed ({status}); nothing is kept, so the next run installs again"
        ));
    }
    if let Some(problem) = installed_problem(into, &pins) {
        let _ = std::fs::remove_dir_all(into.join("node_modules"));
        return Err(problem);
    }
    std::fs::write(&stamp, &lock)
        .map_err(|error| format!("cannot write {}: {error}", stamp.display()))?;
    println!(
        "parity-fetch: installed {SDK_PACKAGE} {} and {ZOD_PACKAGE} {} into {}",
        pins.sdk,
        pins.zod,
        into.display()
    );
    Ok(into.to_path_buf())
}

/// `cargo xtask parity-fetch`.
pub fn run_fetch(arguments: &[String]) -> ExitCode {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .map_or_else(|| PathBuf::from("."), Path::to_path_buf);
    let mut parity = root.join("parity");
    let mut into = root.join("target").join("parity-typescript");
    let mut node = None;
    let mut rest = arguments.iter();
    while let Some(argument) = rest.next() {
        let mut value = || rest.next().map(PathBuf::from);
        let slot = match argument.as_str() {
            "--parity" => &mut parity,
            "--into" => &mut into,
            "--node" => {
                node = value();
                if node.is_none() {
                    eprintln!("parity-fetch: --node needs a path");
                    return ExitCode::from(2);
                }
                continue;
            }
            other => {
                eprintln!("parity-fetch: unknown argument {other}");
                return ExitCode::from(2);
            }
        };
        match value() {
            Some(path) => *slot = path,
            None => {
                eprintln!("parity-fetch: {argument} needs a path");
                return ExitCode::from(2);
            }
        }
    }
    let node = node_program(node.as_deref());
    match fetch(&parity.join("drivers"), &into, &node, &npm_program()) {
        Ok(_) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("parity-fetch: {error}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn repository_drivers() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../parity/drivers")
    }

    #[test]
    fn the_constant_the_manifest_and_the_lockfile_name_the_same_sdk_version() {
        let pins = pins(&repository_drivers(), TS_SDK_VERSION).unwrap();
        assert_eq!(pins.sdk, TS_SDK_VERSION);
    }

    #[test]
    fn a_constant_that_differs_from_the_drivers_fails_naming_both_versions() {
        let error = pins(&repository_drivers(), "0.3.999").unwrap_err();
        assert!(
            error.contains("0.3.999") && error.contains(TS_SDK_VERSION),
            "{error}"
        );
    }

    #[test]
    fn a_lockfile_that_differs_from_the_manifest_fails_naming_both_versions() {
        let directory = tempfile::tempdir().unwrap();
        std::fs::copy(
            repository_drivers().join("package.json"),
            directory.path().join("package.json"),
        )
        .unwrap();
        let lock = std::fs::read_to_string(repository_drivers().join("package-lock.json"))
            .unwrap()
            .replace(
                &format!("\"version\": \"{TS_SDK_VERSION}\""),
                "\"version\": \"0.3.334\"",
            );
        std::fs::write(directory.path().join("package-lock.json"), lock).unwrap();
        let error = pins(directory.path(), TS_SDK_VERSION).unwrap_err();
        assert!(
            error.contains("0.3.334") && error.contains(TS_SDK_VERSION),
            "{error}"
        );
    }

    #[test]
    fn the_reference_cli_is_derived_from_the_drivers_package() {
        assert_eq!(reference_cli("0.3.335").as_deref(), Some("2.1.335"));
        assert_eq!(reference_cli("1.0.0"), None);
        let derived = reference_cli_of(&repository_drivers()).unwrap();
        assert_eq!(Some(derived), reference_cli(TS_SDK_VERSION));
    }

    #[test]
    fn npm_ranges_of_the_pins_are_read_as_npm_reads_them() {
        assert!(satisfies("4.6.7", "^4.0.0").unwrap());
        assert!(!satisfies("3.25.0", "^4.0.0").unwrap());
        assert!(!satisfies("5.0.0", "^4.0.0").unwrap());
        assert!(satisfies("26.14.0", ">=18.14.0").unwrap());
        assert!(!satisfies("18.13.9", ">=18.14.0").unwrap());
        assert!(satisfies("0.3.5", "^0.3.1").unwrap());
        assert!(!satisfies("0.4.0", "^0.3.1").unwrap());
        assert!(satisfies("1.2.9", "~1.2.3").unwrap());
        assert!(satisfies("1.0.0", ">=1.0.0 <2.0.0").unwrap());
        assert!(!satisfies("2.0.0", ">=1.0.0 <2.0.0").unwrap());
    }

    #[test]
    fn the_locked_zod_is_inside_the_peer_range_of_the_sdk() {
        assert!(check_zod_peer(&repository_drivers()).unwrap());
    }

    #[test]
    fn a_locked_zod_outside_the_peer_range_of_the_sdk_fails_naming_both() {
        let directory = tempfile::tempdir().unwrap();
        for file in ["package.json", "package-lock.json"] {
            let text = std::fs::read_to_string(repository_drivers().join(file))
                .unwrap()
                .replace("4.6.7", "3.25.76");
            std::fs::write(directory.path().join(file), text).unwrap();
        }
        assert!(!check_zod_peer(directory.path()).unwrap());
        let pins = pins(directory.path(), TS_SDK_VERSION).unwrap();
        assert_eq!(
            (pins.zod.as_str(), pins.zod_peer.as_str()),
            ("3.25.76", "^4.0.0")
        );
    }

    #[test]
    fn a_node_that_does_not_run_fails_naming_it_and_the_minimum() {
        let error = check_node(Path::new("/no/such/node"), ">=18.14.0").unwrap_err();
        assert!(
            error.contains("/no/such/node") && error.contains(">=18.14.0"),
            "{error}"
        );
    }

    #[cfg(unix)]
    mod stand_in {
        use super::super::*;
        use std::os::unix::fs::PermissionsExt;

        fn script(path: &Path, body: &str) {
            std::fs::write(path, format!("#!/bin/sh\n{body}")).unwrap();
            std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755)).unwrap();
        }

        struct Tools {
            directory: tempfile::TempDir,
        }

        impl Tools {
            /// A stand-in Node of `version`, and a stand-in npm that
            /// records its arguments, then installs the two packages, or
            /// fails like an integrity mismatch when `fail` exists.
            fn new(version: &str) -> Self {
                let directory = tempfile::tempdir().unwrap();
                let path = directory.path();
                script(&path.join("node"), &format!("echo v{version}\n"));
                let cli = reference_cli(TS_SDK_VERSION).unwrap();
                script(
                    &path.join("npm"),
                    &format!(
                        "if [ \"$1\" = --version ]; then echo 10.9.8; exit 0; fi\n\
                         echo \"$@\" >> '{record}'\n\
                         if [ -e '{fail}' ]; then echo 'npm error code EINTEGRITY' >&2; mkdir -p node_modules/zod; exit 1; fi\n\
                         mkdir -p node_modules/@anthropic-ai/claude-agent-sdk node_modules/zod\n\
                         printf '{{\"version\":\"{TS_SDK_VERSION}\",\"claudeCodeVersion\":\"{cli}\"}}' > node_modules/@anthropic-ai/claude-agent-sdk/package.json\n\
                         printf '{{\"version\":\"4.6.7\"}}' > node_modules/zod/package.json\n",
                        record = path.join("calls").display(),
                        fail = path.join("fail").display(),
                    ),
                );
                Self { directory }
            }

            fn path(&self, name: &str) -> PathBuf {
                self.directory.path().join(name)
            }

            fn calls(&self) -> Vec<String> {
                std::fs::read_to_string(self.path("calls"))
                    .unwrap_or_default()
                    .lines()
                    .map(str::to_owned)
                    .collect()
            }

            fn fetch(&self, into: &Path) -> Result<PathBuf, String> {
                fetch(
                    &Path::new(env!("CARGO_MANIFEST_DIR")).join("../parity/drivers"),
                    into,
                    &self.path("node"),
                    &self.path("npm"),
                )
            }
        }

        #[test]
        fn a_tree_installed_from_the_same_lockfile_is_not_installed_again() {
            let tools = Tools::new("26.14.0");
            let into = tempfile::tempdir().unwrap();
            tools.fetch(into.path()).unwrap();
            assert_eq!(
                tools.calls(),
                ["ci --ignore-scripts --omit=optional --legacy-peer-deps --no-audit --no-fund"]
            );
            tools.fetch(into.path()).unwrap();
            assert_eq!(tools.calls().len(), 1, "npm ran again: {:?}", tools.calls());
        }

        #[test]
        fn a_failed_install_keeps_nothing_and_the_next_run_installs_again() {
            let tools = Tools::new("26.14.0");
            let into = tempfile::tempdir().unwrap();
            std::fs::write(tools.path("fail"), "").unwrap();
            let error = tools.fetch(into.path()).unwrap_err();
            assert!(error.contains("`npm ci` failed"), "{error}");
            assert!(!into.path().join("node_modules").exists());
            std::fs::remove_file(tools.path("fail")).unwrap();
            tools.fetch(into.path()).unwrap();
            assert_eq!(tools.calls().len(), 2);
        }

        #[test]
        fn a_node_older_than_the_engines_of_the_sdk_fails_before_any_download() {
            let tools = Tools::new("18.13.0");
            let into = tempfile::tempdir().unwrap();
            let error = tools.fetch(into.path()).unwrap_err();
            assert!(
                error.contains("18.13.0") && error.contains(">=18.14.0"),
                "{error}"
            );
            assert!(tools.calls().is_empty());
        }

        #[test]
        fn a_missing_npm_fails_before_any_download_naming_it() {
            let tools = Tools::new("26.14.0");
            let into = tempfile::tempdir().unwrap();
            let error = fetch(
                &Path::new(env!("CARGO_MANIFEST_DIR")).join("../parity/drivers"),
                into.path(),
                &tools.path("node"),
                Path::new("/no/such/npm"),
            )
            .unwrap_err();
            assert!(
                error.contains("/no/such/npm") && error.contains(">=18.14.0"),
                "{error}"
            );
        }
    }
}
