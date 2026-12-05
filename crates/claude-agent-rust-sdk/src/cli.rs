//! Locating the CLI executable.
//!
//! [`find_cli`] searches, in order: the install directory reserved for this
//! crate, the directories of `PATH`, then the locations the official
//! installers use. In the reserved directory, `<reserved>/<CLI_VERSION>/`
//! comes first, where `install_cli()` (feature `install-cli`) puts the
//! release the crate is tested against, then the directory itself, where a
//! program may place a release of its choice; a CLI placed there wins over
//! `PATH`. The `cli_path` option, when set, bypasses the search.
//!
//! On Windows only a native `claude.exe` is accepted, and only absolute
//! `PATH` entries are searched, so the working directory never provides the
//! executable. `PATH` is split on `;` as written, as the Python SDK splits
//! it, so an entry written with quotes is not absolute and is skipped. Batch scripts (`.bat`, `.cmd`) are refused: Windows runs
//! them through `cmd.exe`, which re-parses the whole command line and can
//! execute commands injected through argument values.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use crate::error::{Error, Result};

#[cfg(feature = "install-cli")]
mod install;
#[cfg(feature = "install-cli")]
#[cfg_attr(docsrs, doc(cfg(feature = "install-cli")))]
pub use install::{CliInstaller, install_cli};

const MANAGED_DIR_NAME: &str = "claude-agent-rust-sdk";
const MANAGED_CLI_SUBDIR: &str = "cli";
const UNIX_CLI_NAME: &str = "claude";
const WINDOWS_CLI_NAME: &str = "claude.exe";

const NOT_FOUND_UNIX: &str = "Claude Code not found. Install with:\n  \
    npm install -g @anthropic-ai/claude-code\n\
    \nIf already installed locally, try:\n  \
    export PATH=\"$HOME/node_modules/.bin:$PATH\"\n\
    \nOr provide the path via ClaudeAgentOptions:\n  \
    ClaudeAgentOptions::builder().cli_path(\"/path/to/claude\")";

const NOT_FOUND_WINDOWS: &str = "Claude Code not found. Install the native claude.exe with \
    (PowerShell):\n  \
    irm https://claude.ai/install.ps1 | iex\n\
    \nOr provide the path to a claude.exe via ClaudeAgentOptions:\n  \
    ClaudeAgentOptions::builder().cli_path(\"C:\\\\path\\\\to\\\\claude.exe\")\n\
    \n(npm install -g @anthropic-ai/claude-code produces a claude.cmd shim, which this SDK \
    refuses to run on Windows.)";

/// Appended to the not-found message when the `install-cli` feature is on.
const INSTALL_HINT: &str = "\n\nOr install the release this crate is tested against, where it \
    looks first:\n  claude_agent_rust_sdk::cli::install_cli().await";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Platform {
    Windows,
    Unix,
}

impl Platform {
    pub(crate) const fn current() -> Self {
        if cfg!(windows) {
            Self::Windows
        } else {
            Self::Unix
        }
    }

    const fn cli_name(self) -> &'static str {
        match self {
            Self::Windows => WINDOWS_CLI_NAME,
            Self::Unix => UNIX_CLI_NAME,
        }
    }
}

/// Directory reserved for a CLI installed for this crate, searched before
/// `PATH`. The crate writes there only through `install_cli()`. It is
/// `%LOCALAPPDATA%\claude-agent-rust-sdk\cli` on Windows,
/// `~/Library/Application Support/claude-agent-rust-sdk/cli` on macOS, and
/// `$XDG_DATA_HOME/claude-agent-rust-sdk/cli` (default
/// `~/.local/share/claude-agent-rust-sdk/cli`) elsewhere. Returns `None` when
/// the base directory cannot be determined.
fn managed_install_dir() -> Option<PathBuf> {
    let base = if cfg!(windows) {
        absolute_from_env("LOCALAPPDATA")?
    } else if cfg!(target_os = "macos") {
        std::env::home_dir()?
            .join("Library")
            .join("Application Support")
    } else {
        match absolute_from_env("XDG_DATA_HOME") {
            Some(data_home) => data_home,
            None => std::env::home_dir()?.join(".local").join("share"),
        }
    };
    Some(base.join(MANAGED_DIR_NAME).join(MANAGED_CLI_SUBDIR))
}

fn absolute_from_env(name: &str) -> Option<PathBuf> {
    let path = PathBuf::from(std::env::var_os(name)?);
    path.is_absolute().then_some(path)
}

/// Finds the CLI executable without spawning anything.
///
/// The install directory reserved for the crate is searched first, so a
/// release placed there is pinned for every program on the machine that
/// uses the crate, as the Python wheel pins the CLI it bundles:
/// `%LOCALAPPDATA%\claude-agent-rust-sdk\cli` on Windows,
/// `~/Library/Application Support/claude-agent-rust-sdk/cli` on macOS, and
/// `$XDG_DATA_HOME/claude-agent-rust-sdk/cli` (default
/// `~/.local/share/claude-agent-rust-sdk/cli`) elsewhere. Within it,
/// `<CLI_VERSION>/claude` (`claude.exe` on Windows), the release this crate
/// is tested against, comes before `claude` itself. Then come the
/// directories of `PATH` and the locations the official installers use.
///
/// The crate writes into the reserved directory only when the program
/// calls `install_cli()` of the `install-cli` feature, which installs
/// [`CLI_VERSION`](crate::CLI_VERSION) in `<reserved>/<CLI_VERSION>/`.
///
/// # Errors
///
/// Returns [`ErrorKind::CliNotFound`](crate::ErrorKind::CliNotFound), with install instructions, when no
/// location holds the executable.
pub fn find_cli() -> Result<PathBuf> {
    CliLocator::from_environment().find()
}

const SYSTEM_CLI: &str = "/usr/local/bin/claude";

/// Python's `os.defpath`, which `shutil.which` searches when `PATH` is not
/// set and the system names no search path.
#[cfg(unix)]
const DEFAULT_SEARCH_PATH: &str = "/bin:/usr/bin";

/// The directories searched for the CLI: `PATH`, or on Unix, when it is not
/// set, the search path of the system, as `shutil.which` does. Windows
/// searches nothing without `PATH`, as upstream does.
fn search_path(variable: Option<OsString>) -> Option<OsString> {
    #[cfg(unix)]
    {
        variable.or_else(|| {
            #[cfg(any(target_os = "linux", target_os = "macos"))]
            let system = crate::process::sys::system_search_path();
            #[cfg(not(any(target_os = "linux", target_os = "macos")))]
            let system: Option<String> = None;
            Some(OsString::from(
                system.unwrap_or_else(|| DEFAULT_SEARCH_PATH.to_owned()),
            ))
        })
    }
    #[cfg(not(unix))]
    {
        variable
    }
}

#[derive(Debug, Clone)]
pub(crate) struct CliLocator {
    pub(crate) platform: Platform,
    pub(crate) search_path: Option<OsString>,
    pub(crate) home: Option<PathBuf>,
    pub(crate) managed_dir: Option<PathBuf>,
    /// The system-wide location searched on Unix, `/usr/local/bin/claude`.
    /// Tests point it into a temporary directory so the result does not
    /// depend on what the machine has installed.
    pub(crate) system_cli: PathBuf,
}

impl CliLocator {
    pub(crate) fn from_environment() -> Self {
        Self {
            platform: Platform::current(),
            search_path: search_path(std::env::var_os("PATH")),
            home: std::env::home_dir(),
            managed_dir: managed_install_dir(),
            system_cli: PathBuf::from(SYSTEM_CLI),
        }
    }

    pub(crate) fn find(&self) -> Result<PathBuf> {
        let name = self.platform.cli_name();
        if let Some(managed) = &self.managed_dir {
            let pinned = managed.join(crate::CLI_VERSION).join(name);
            let candidate = if pinned.is_file() {
                pinned
            } else {
                managed.join(name)
            };
            if candidate.is_file() {
                tracing::info!(path = %candidate.display(), "using the Claude Code CLI of the reserved install directory");
                return Ok(candidate);
            }
        }
        if let Some(found) = self.search_path_entries(name) {
            return Ok(found);
        }
        self.known_locations()
            .into_iter()
            .find(|candidate| candidate.is_file())
            .ok_or_else(|| self.not_found())
    }

    fn search_path_entries(&self, name: &str) -> Option<PathBuf> {
        let search_path = self.search_path.as_ref()?;
        if search_path.is_empty() {
            return None;
        }
        split_search_path(search_path, self.platform)
            .into_iter()
            .find_map(|directory| match self.platform {
                Platform::Windows => {
                    let candidate = directory.join(name);
                    (directory.is_absolute() && candidate.is_file()).then_some(candidate)
                }
                Platform::Unix => {
                    let candidate = if directory.as_os_str().is_empty() {
                        PathBuf::from(name)
                    } else {
                        directory.join(name)
                    };
                    is_executable_file(&candidate).then_some(candidate)
                }
            })
    }

    fn known_locations(&self) -> Vec<PathBuf> {
        let home = self.home.as_deref();
        let under_home = |relative: &[&str]| {
            home.map(|home| {
                relative
                    .iter()
                    .fold(home.to_path_buf(), |path, part| path.join(part))
            })
        };
        let locations = match self.platform {
            Platform::Windows => vec![under_home(&[".local", "bin", WINDOWS_CLI_NAME])],
            Platform::Unix => vec![
                under_home(&[".npm-global", "bin", UNIX_CLI_NAME]),
                Some(self.system_cli.clone()),
                under_home(&[".local", "bin", UNIX_CLI_NAME]),
                under_home(&["node_modules", ".bin", UNIX_CLI_NAME]),
                under_home(&[".yarn", "bin", UNIX_CLI_NAME]),
                under_home(&[".claude", "local", UNIX_CLI_NAME]),
            ],
        };
        locations.into_iter().flatten().collect()
    }

    fn not_found(&self) -> Error {
        let message = match self.platform {
            Platform::Windows => NOT_FOUND_WINDOWS,
            Platform::Unix => NOT_FOUND_UNIX,
        };
        if cfg!(feature = "install-cli") {
            return Error::cli_not_found(Some(&format!("{message}{INSTALL_HINT}")), None);
        }
        Error::cli_not_found(Some(message), None)
    }
}

/// The entries of a `PATH` value, each kept as written, as Python's
/// `os.environ["PATH"].split(os.pathsep)` gives them
/// (`subprocess_cli.py:280-289`). On Windows the value is split on `;`
/// without removing quotes, where `std::env::split_paths` removes them: a
/// quoted entry (`"C:\Tools\Claude"`) is then not absolute and is skipped,
/// as Python's `os.path.isabs` check skips it (`subprocess_cli.py:288`). On Unix nothing is quoted, and the value is split on
/// `:` as `split_paths` does, without converting it to UTF-8.
fn split_search_path(value: &std::ffi::OsStr, platform: Platform) -> Vec<PathBuf> {
    match platform {
        Platform::Windows => value
            .to_string_lossy()
            .split(';')
            .map(PathBuf::from)
            .collect(),
        Platform::Unix => std::env::split_paths(value).collect(),
    }
}

/// A file, not a directory, that this process may execute: the check of
/// `shutil.which` on Unix.
#[cfg(unix)]
fn is_executable_file(path: &Path) -> bool {
    path.is_file() && crate::process::sys::may_execute(path)
}

#[cfg(not(unix))]
fn is_executable_file(path: &Path) -> bool {
    path.is_file()
}

pub(crate) fn is_windows_batch_cli(cli_path: &str) -> bool {
    cli_path
        .replace('\\', "/")
        .split('/')
        .flat_map(|component| component.split(':'))
        .any(|segment| {
            let name = segment.trim_end_matches(['.', ' ']).to_lowercase();
            name.ends_with(".bat") || name.ends_with(".cmd")
        })
}

pub(crate) fn reject_windows_batch_cli(cli_path: &Path, platform: Platform) -> Result<()> {
    if platform != Platform::Windows || !is_windows_batch_cli(&cli_path.to_string_lossy()) {
        return Ok(());
    }
    Err(Error::spawn(format!(
        "Refusing to execute batch script {:?}: Windows runs .bat/.cmd files via cmd.exe, which \
         can execute commands injected through CLI arguments, and no reliable escaping for \
         cmd.exe exists. Use a native claude executable instead: install the CLI natively (irm \
         https://claude.ai/install.ps1 | iex), or point the cli_path option at a claude.exe.",
        cli_path.display().to_string()
    )))
}

#[cfg(test)]
mod tests {
    /// Python splits `PATH` on `;` without removing quotes and searches
    /// only absolute entries (`subprocess_cli.py:280-289`): an empty, a
    /// quoted and a relative entry are kept as written, and none of them is
    /// searched.
    #[test]
    fn windows_path_entries_are_kept_as_written_and_only_absolute_ones_are_searched() {
        let root = tempfile::tempdir().unwrap();
        let quoted_dir = root.path().join("quoted");
        add(&quoted_dir, "claude.exe");
        add(&root.path().join("relative"), "claude.exe");
        let plain_dir = root.path().join("plain");
        let plain = add(&plain_dir, "claude.exe");
        let quoted = format!("\"{}\"", quoted_dir.display());
        let value = OsString::from(format!(";;{quoted};relative;{}", plain_dir.display()));

        let entries = super::split_search_path(&value, Platform::Windows);
        assert_eq!(
            entries,
            [
                PathBuf::new(),
                PathBuf::new(),
                PathBuf::from(&quoted),
                PathBuf::from("relative"),
                plain_dir.clone(),
            ]
        );
        let searched: Vec<&PathBuf> = entries.iter().filter(|entry| entry.is_absolute()).collect();
        assert_eq!(searched, [&plain_dir]);

        let mut locator = locator(Platform::Windows, root.path(), &[]);
        locator.search_path = Some(value);
        assert_eq!(locator.find().unwrap(), plain);
        locator.search_path = Some(OsString::from(format!(";;{quoted};relative")));
        not_found_message(locator.find());
    }

    /// The Unix split is the host's `std::env::split_paths`, so it splits
    /// on `:` only on a Unix host.
    #[cfg(unix)]
    #[test]
    fn unix_path_entries_are_split_on_colons() {
        let value = std::ffi::OsString::from("/usr/bin::\"/opt/q\":rel");
        assert_eq!(
            super::split_search_path(&value, Platform::Unix),
            [
                PathBuf::from("/usr/bin"),
                PathBuf::new(),
                PathBuf::from("\"/opt/q\""),
                PathBuf::from("rel"),
            ]
        );
    }

    #[test]
    fn an_unset_path_searches_the_system_path_on_unix_and_nothing_on_windows() {
        let set = std::ffi::OsString::from("/opt/tools");
        assert_eq!(super::search_path(Some(set.clone())), Some(set));
        let unset = super::search_path(None);
        if cfg!(unix) {
            let unset = unset.expect("a default search path");
            assert!(
                std::env::split_paths(&unset)
                    .any(|entry| entry == std::path::Path::new("/usr/bin")),
                "{unset:?}"
            );
        } else {
            assert_eq!(unset, None);
        }
    }

    use std::ffi::OsString;
    use std::path::{Path, PathBuf};

    use super::{CliLocator, Platform, is_windows_batch_cli, reject_windows_batch_cli};
    use crate::error::ErrorKind;

    fn add(directory: &Path, name: &str) -> PathBuf {
        std::fs::create_dir_all(directory).unwrap();
        let path = directory.join(name);
        std::fs::write(&path, b"").unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
        }
        path
    }

    /// A `PATH` value of `entries`, joined with the separator of
    /// `platform`.
    fn path_value(platform: Platform, entries: &[PathBuf]) -> OsString {
        match platform {
            Platform::Windows => OsString::from(
                entries
                    .iter()
                    .map(|entry| entry.to_string_lossy())
                    .collect::<Vec<_>>()
                    .join(";"),
            ),
            Platform::Unix => std::env::join_paths(entries).unwrap(),
        }
    }

    fn locator(platform: Platform, root: &Path, entries: &[PathBuf]) -> CliLocator {
        CliLocator {
            platform,
            search_path: Some(path_value(platform, entries)),
            home: Some(root.join("home")),
            managed_dir: None,
            system_cli: root.join("usr").join("local").join("bin").join("claude"),
        }
    }

    fn not_found_message(result: crate::error::Result<PathBuf>) -> String {
        match result {
            Err(error) if error.kind() == ErrorKind::CliNotFound => error.to_string(),
            other => panic!("expected CliNotFound, got {other:?}"),
        }
    }

    #[test]
    fn windows_finds_native_exe_on_path() {
        let root = tempfile::tempdir().unwrap();
        let exe = add(&root.path().join("bin"), "claude.exe");
        let found = locator(
            Platform::Windows,
            root.path(),
            &[root.path().join("missing"), root.path().join("bin")],
        )
        .find()
        .unwrap();
        assert_eq!(found, exe);
    }

    #[test]
    fn windows_never_searches_relative_path_entries() {
        let root = tempfile::tempdir().unwrap();
        let exe = add(&root.path().join("bin"), "claude.exe");
        let mut locator = locator(Platform::Windows, root.path(), &[]);
        locator.search_path = Some(path_value(
            Platform::Windows,
            &[
                PathBuf::new(),
                PathBuf::from("."),
                PathBuf::from("tools"),
                root.path().join("bin"),
            ],
        ));
        assert_eq!(locator.find().unwrap(), exe);

        locator.search_path = Some(path_value(
            Platform::Windows,
            &[PathBuf::new(), PathBuf::from(".")],
        ));
        not_found_message(locator.find());
    }

    #[test]
    fn windows_shim_and_wrapper_do_not_shadow_native_exe() {
        let root = tempfile::tempdir().unwrap();
        add(&root.path().join("npm"), "claude.cmd");
        add(&root.path().join("npm"), "claude.exe.cmd");
        add(&root.path().join("wsl"), "claude");
        let exe = add(&root.path().join("bin"), "claude.exe");
        let found = locator(
            Platform::Windows,
            root.path(),
            &[
                root.path().join("npm"),
                root.path().join("wsl"),
                root.path().join("bin"),
            ],
        )
        .find()
        .unwrap();
        assert_eq!(found, exe);
    }

    #[test]
    fn windows_shim_only_machine_gets_the_native_install_message() {
        let root = tempfile::tempdir().unwrap();
        add(&root.path().join("npm"), "claude.cmd");
        let message = not_found_message(
            locator(Platform::Windows, root.path(), &[root.path().join("npm")]).find(),
        );
        assert!(message.contains("claude.cmd shim"));
        assert!(message.contains("install.ps1"));
        assert!(message.contains("claude.exe"));
        assert!(message.find("install.ps1").unwrap() < message.find("npm").unwrap());
        assert!(message.contains("refuses"));
    }

    #[test]
    fn windows_path_hit_does_not_need_a_home_directory() {
        let root = tempfile::tempdir().unwrap();
        let exe = add(&root.path().join("bin"), "claude.exe");
        let mut locator = locator(Platform::Windows, root.path(), &[root.path().join("bin")]);
        locator.home = None;
        assert_eq!(locator.find().unwrap(), exe);
    }

    #[test]
    fn windows_native_installer_location_is_the_fallback() {
        let root = tempfile::tempdir().unwrap();
        let bin = root.path().join("home").join(".local").join("bin");
        let exe = add(&bin, "claude.exe");
        add(&bin, "claude");
        let found = locator(
            Platform::Windows,
            root.path(),
            &[root.path().join("missing")],
        )
        .find()
        .unwrap();
        assert_eq!(found, exe);
    }

    #[test]
    fn unix_finds_the_cli_on_path_before_known_locations() {
        let root = tempfile::tempdir().unwrap();
        let on_path = add(&root.path().join("bin"), "claude");
        add(
            &root.path().join("home").join(".local").join("bin"),
            "claude",
        );
        let found = locator(Platform::Unix, root.path(), &[root.path().join("bin")])
            .find()
            .unwrap();
        assert_eq!(found, on_path);
    }

    /// `shutil.which` asks the kernel (`os.access(X_OK)`), so a file whose
    /// execute bits belong only to others is not the CLI of its owner, and
    /// an empty `PATH` searches nothing.
    #[cfg(unix)]
    #[test]
    fn unix_skips_a_file_its_user_may_not_execute_and_an_empty_path_searches_nothing() {
        use std::os::unix::fs::{MetadataExt, PermissionsExt};

        let root = tempfile::tempdir().unwrap();
        let denied = add(&root.path().join("denied"), "claude");
        std::fs::set_permissions(&denied, std::fs::Permissions::from_mode(0o611)).unwrap();
        let allowed = add(&root.path().join("allowed"), "claude");
        let entries = [root.path().join("denied"), root.path().join("allowed")];
        let found = locator(Platform::Unix, root.path(), &entries)
            .find()
            .unwrap();
        if std::fs::metadata(&denied).unwrap().uid() != 0 {
            assert_eq!(found, allowed);
        }

        let mut empty = locator(Platform::Unix, root.path(), &[]);
        empty.search_path = Some(OsString::new());
        assert_eq!(empty.search_path_entries("claude"), None);
    }

    #[test]
    fn unix_falls_back_to_known_locations_in_upstream_order() {
        let root = tempfile::tempdir().unwrap();
        let home = root.path().join("home");
        let yarn = add(&home.join(".yarn").join("bin"), "claude");
        add(&home.join(".claude").join("local"), "claude");
        let locator = locator(Platform::Unix, root.path(), &[root.path().join("missing")]);
        assert_eq!(locator.find().unwrap(), yarn);

        let local = add(&home.join(".local").join("bin"), "claude");
        assert_eq!(locator.find().unwrap(), local);

        let system = add(&root.path().join("usr").join("local").join("bin"), "claude");
        assert_eq!(locator.find().unwrap(), system);

        let npm_global = add(&home.join(".npm-global").join("bin"), "claude");
        assert_eq!(locator.find().unwrap(), npm_global);
    }

    #[test]
    fn unix_not_found_message_gives_the_install_instruction() {
        let root = tempfile::tempdir().unwrap();
        let mut locator = locator(Platform::Unix, root.path(), &[]);
        locator.search_path = Some(OsString::new());
        let message = not_found_message(locator.find());
        assert!(message.starts_with(
            "Claude Code not found. Install with:\n  npm install -g @anthropic-ai/claude-code\n"
        ));
        assert!(!message.contains("install.ps1"));
    }

    #[test]
    fn the_not_found_message_shows_the_rust_call_where_upstream_shows_python() {
        let root = tempfile::tempdir().unwrap();
        for platform in [Platform::Unix, Platform::Windows] {
            let mut locator = locator(platform, root.path(), &[]);
            locator.search_path = Some(OsString::new());
            let message = not_found_message(locator.find());
            assert!(
                message.contains("ClaudeAgentOptions::builder().cli_path(\""),
                "{message}"
            );
            assert!(
                !message.contains("ClaudeAgentOptions(cli_path="),
                "{message}"
            );
            assert!(!message.contains("wheel"), "{message}");
        }
    }

    #[test]
    fn managed_install_directory_takes_precedence_over_path() {
        let root = tempfile::tempdir().unwrap();
        for platform in [Platform::Windows, Platform::Unix] {
            let name = platform.cli_name();
            add(&root.path().join("bin"), name);
            let managed = add(&root.path().join("managed"), name);
            let mut locator = locator(platform, root.path(), &[root.path().join("bin")]);
            locator.managed_dir = Some(root.path().join("managed"));
            assert_eq!(locator.find().unwrap(), managed);
        }
    }

    /// The release `install_cli()` puts in `<reserved>/<CLI_VERSION>/` comes
    /// before a CLI placed in the reserved directory itself, and both
    /// before `PATH`, as the Python SDK runs the CLI its wheel bundles
    /// before any other.
    #[test]
    fn the_pinned_release_of_the_reserved_directory_is_found_first() {
        let root = tempfile::tempdir().unwrap();
        for platform in [Platform::Windows, Platform::Unix] {
            let name = platform.cli_name();
            let managed = root.path().join("managed");
            add(&root.path().join("bin"), name);
            add(&managed, name);
            let pinned = add(&managed.join(crate::CLI_VERSION), name);
            let mut locator = locator(platform, root.path(), &[root.path().join("bin")]);
            locator.managed_dir = Some(managed);
            assert_eq!(locator.find().unwrap(), pinned);
        }
    }

    /// A release of another version in the reserved directory is not the
    /// one the crate is tested against: the search goes on to `PATH`.
    #[test]
    fn a_release_of_another_version_in_the_reserved_directory_is_skipped() {
        let root = tempfile::tempdir().unwrap();
        for platform in [Platform::Windows, Platform::Unix] {
            let name = platform.cli_name();
            let managed = root.path().join("managed");
            let on_path = add(&root.path().join("bin"), name);
            add(&managed.join("2.1.1"), name);
            let mut locator = locator(platform, root.path(), &[root.path().join("bin")]);
            locator.managed_dir = Some(managed);
            assert_eq!(locator.find().unwrap(), on_path);
        }
    }

    #[test]
    fn batch_scripts_are_recognized_under_every_spelling() {
        for path in [
            "C:\\tools\\claude.bat",
            "C:\\tools\\claude.cmd.",
            "C:\\tools\\claude.CMD ",
            "C:\\tools\\claude.cmd:stream",
            "C:\\tools\\.cmd",
            "C:claude.cmd",
            "C:/tools/claude.cmd",
            "\\\\server\\share\\claude.cmd",
            "C:\\tools\\claude.cmd\\.",
            "C:\\tools\\claude.cmd\\x\\..",
            "C:\\tools\\claude.cmd\\x\\.. ",
            "C:\\tools\\claude.cmd\\x\\.. .",
            "C:\\tools\\claude.cmd\\\\.",
            "C:/tools/claude.cmd//x/..",
            "C:\\tools\\claude.cmd\\",
            "C:\\tools\\claude.cmd\\...",
            "C:\\tools\\claude.cmd\\....",
            "C:\\tools\\claude:evil.cmd",
            "C:\\tools\\claude.exe:evil.cmd",
            ":claude.cmd",
            "C:\\tools\\claude.cmd\\...\\..",
            "C:\\tools\\claude.cmd\\. .\\..",
            "C:\\tools\\claude.cmd\\ \\..",
            "C:\\tools\\claude.cmd\\.. \\..",
        ] {
            assert!(is_windows_batch_cli(path), "{path:?}");
            let refusal = reject_windows_batch_cli(Path::new(path), Platform::Windows);
            match refusal {
                Err(error) if error.kind() == ErrorKind::Spawn => {
                    assert!(error.to_string().contains("batch script"), "{path:?}");
                }
                other => panic!("expected a refusal for {path:?}, got {other:?}"),
            }
        }
    }

    #[test]
    fn native_executables_are_not_batch_scripts() {
        for path in [
            "C:\\Users\\u\\.local\\bin\\claude.EXE",
            "/usr/local/bin/claude",
            "C:\\tools\\cmd\\claude.exe",
            "C:\\tools\\batch\\claude.exe",
        ] {
            assert!(!is_windows_batch_cli(path), "{path:?}");
        }
    }

    #[test]
    fn batch_guard_is_a_no_op_off_windows() {
        assert!(reject_windows_batch_cli(Path::new("/odd/claude.cmd"), Platform::Unix).is_ok());
    }
}
