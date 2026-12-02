//! Where the CLI keeps transcripts: the config directory, the projects
//! directory, and the name of the directory of each project.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use indexmap::IndexMap;
use serde_json::{Map, Value};
use unicode_normalization::UnicodeNormalization;

use super::lite::read_session_lite;

const CONFIG_DIR_VARIABLE: &str = "CLAUDE_CONFIG_DIR";

/// Longest sanitized directory name kept whole. Most filesystems limit a
/// path component to 255 bytes; the rest is room for the hash suffix.
pub(crate) const MAX_SANITIZED_LENGTH: usize = 200;

const WORKTREE_LIST_LIMIT: Duration = Duration::from_secs(5);
const WORKTREE_POLL_INTERVAL: Duration = Duration::from_millis(10);

fn nfc(text: &str) -> String {
    text.nfc().collect()
}

/// The units the CLI counts when it names a project directory.
///
/// The CLI runs on JavaScript, whose strings are sequences of UTF-16 code
/// units: a character outside the Basic Multilingual Plane counts twice.
/// Both the length limit and the hash go through this one function.
fn code_units(text: &str) -> impl Iterator<Item = u16> + '_ {
    text.encode_utf16()
}

/// 32-bit hash of the CLI, in base 36: `h = h * 31 + unit` on signed 32
/// bits, then the absolute value.
pub(crate) fn simple_hash(text: &str) -> String {
    let hash = code_units(text).fold(0_i32, |hash, unit| {
        hash.wrapping_mul(31).wrapping_add(i32::from(unit))
    });
    to_base36(u64::from(hash.unsigned_abs()))
}

fn to_base36(mut value: u64) -> String {
    const DIGITS: &[u8; 36] = b"0123456789abcdefghijklmnopqrstuvwxyz";
    if value == 0 {
        return "0".to_owned();
    }
    let mut digits = Vec::new();
    while value > 0 {
        digits.push(char::from(DIGITS[usize::try_from(value % 36).unwrap_or(0)]));
        value /= 36;
    }
    digits.iter().rev().collect()
}

/// The sanitized form of a path before any cut: every UTF-16 unit outside
/// `[a-zA-Z0-9]` becomes `-`.
fn full_sanitize(name: &str) -> String {
    code_units(name)
        .map(|unit| match u8::try_from(unit) {
            Ok(byte) if byte.is_ascii_alphanumeric() => char::from(byte),
            _ => '-',
        })
        .collect()
}

/// Makes a path safe as a directory name: every unit outside
/// `[a-zA-Z0-9]` becomes `-`, and a name over 200 units is cut and suffixed
/// with `-` and the hash of the unsanitized path.
pub(crate) fn sanitize_path(name: &str) -> String {
    let sanitized = full_sanitize(name);
    if sanitized.len() <= MAX_SANITIZED_LENGTH {
        return sanitized;
    }
    format!(
        "{}-{}",
        &sanitized[..MAX_SANITIZED_LENGTH],
        simple_hash(name)
    )
}

/// The config directory of the CLI: `CLAUDE_CONFIG_DIR` when set and not
/// empty, otherwise `~/.claude`, normalized to NFC. `None` when the
/// variable is unset and the home directory cannot be found, where
/// upstream's `Path.home()` raises.
pub(crate) fn config_home_dir() -> Option<PathBuf> {
    config_home_dir_from(std::env::var_os(CONFIG_DIR_VARIABLE), std::env::home_dir())
}

/// [`config_home_dir`] from the value of the variable and the home
/// directory. A value that is not UTF-8 is kept as it is, byte for byte,
/// as Python keeps it through `os.environ`; only text is normalized.
fn config_home_dir_from(variable: Option<OsString>, home: Option<PathBuf>) -> Option<PathBuf> {
    match variable {
        Some(directory) if !directory.is_empty() => Some(nfc_path(PathBuf::from(directory))),
        _ => home.map(|home| nfc_path(home.join(".claude"))),
    }
}

/// A path normalized to NFC when it is text, unchanged otherwise.
fn nfc_path(path: PathBuf) -> PathBuf {
    match path.to_str() {
        Some(text) => PathBuf::from(nfc(text)),
        None => path,
    }
}

/// The projects directory. `env` is consulted before the environment of
/// this process, so a `CLAUDE_CONFIG_DIR` passed to the child resolves the
/// directory the child writes to. `None` as [`config_home_dir`] gives it.
pub(crate) fn projects_dir(env: Option<&IndexMap<String, String>>) -> Option<PathBuf> {
    if let Some(directory) = env
        .and_then(|env| env.get(CONFIG_DIR_VARIABLE))
        .filter(|directory| !directory.is_empty())
    {
        return Some(PathBuf::from(nfc(directory)).join("projects"));
    }
    config_home_dir().map(|directory| directory.join("projects"))
}

/// Resolves a directory to its canonical form: the real path, normalized
/// to NFC. An empty path is the current directory, as for `realpath`.
///
/// Like Python's `os.path.realpath`, a path that does not exist yet keeps
/// its missing tail but has its longest existing ancestor resolved, so
/// symbolic links (`/var` on macOS) and Windows short names (`RUNNER~1`)
/// above it give the same key as once it exists. In the missing tail `.`
/// is dropped and `..` removes the segment before it; resolution starts
/// again from an existing directory a `..` leads back to. The empty path,
/// like `.`, names the current directory.
pub(crate) fn canonicalize_path(directory: &Path) -> String {
    let directory = if directory.as_os_str().is_empty() {
        Path::new(".")
    } else {
        directory
    };
    let absolute = std::path::absolute(directory).unwrap_or_else(|_| directory.to_path_buf());
    let resolved = match std::fs::canonicalize(&absolute) {
        Ok(real) => strip_verbatim_prefix(real),
        Err(_) => resolve_with_missing_tail(&absolute),
    };
    nfc(&resolved.to_string_lossy())
}

/// Resolves an absolute path one segment at a time, as `realpath` does
/// when a segment is missing: each existing prefix is replaced by its real
/// path, and the segments below a missing one are joined as they are.
fn resolve_with_missing_tail(absolute: &Path) -> PathBuf {
    use std::path::Component;

    let mut resolved = PathBuf::new();
    let mut missing_depth = 0_usize;
    for component in absolute.components() {
        match component {
            Component::Prefix(_) | Component::RootDir => resolved.push(component),
            Component::CurDir => {}
            Component::ParentDir => {
                resolved.pop();
                missing_depth = missing_depth.saturating_sub(1);
            }
            Component::Normal(name) => {
                resolved.push(name);
                if missing_depth > 0 {
                    missing_depth += 1;
                } else if let Ok(real) = std::fs::canonicalize(&resolved) {
                    resolved = strip_verbatim_prefix(real);
                } else {
                    missing_depth = 1;
                }
            }
        }
    }
    resolved
}

/// Windows canonical paths carry the `\\?\` verbatim prefix, which the CLI
/// never sees in its working directory.
fn strip_verbatim_prefix(path: PathBuf) -> PathBuf {
    let text = path.to_string_lossy();
    if let Some(rest) = text.strip_prefix(r"\\?\UNC\") {
        return PathBuf::from(format!(r"\\{rest}"));
    }
    match text.strip_prefix(r"\\?\") {
        Some(rest) if rest.as_bytes().get(1) == Some(&b':') => PathBuf::from(rest),
        _ => path,
    }
}

/// A directory name as the platform compares it: without case on Windows,
/// byte for byte elsewhere, as the CLI does.
pub(crate) fn fold_case(name: &str) -> String {
    if cfg!(windows) {
        name.to_lowercase()
    } else {
        name.to_owned()
    }
}

/// Finds the project directories of a canonical path under `projects`, as
/// the CLI does.
///
/// The exact directory comes first when it exists, taken without reading
/// its transcripts. For a sanitized name over 200 units the hash suffix may
/// differ from the one this crate computes (older CLI builds hashed with
/// `Bun.hash`), so every other directory named by the 200-unit prefix
/// followed by `-` is a candidate, and it is kept only when one of its
/// transcripts records `project_path` (see [`dir_belongs_to_project`]):
/// two long paths can share the prefix. Candidates are sorted by name,
/// without case on Windows and byte for byte elsewhere.
pub(crate) fn find_project_dirs_in(projects: &Path, project_path: &str) -> Vec<PathBuf> {
    let sanitized = sanitize_path(project_path);
    let exact = projects.join(&sanitized);
    let mut found: Vec<PathBuf> = Vec::new();
    if exact.is_dir() {
        found.push(exact);
    }
    if sanitized.len() <= MAX_SANITIZED_LENGTH {
        return found;
    }
    let prefix = fold_case(&format!("{}-", &sanitized[..MAX_SANITIZED_LENGTH]));
    let exact_name = fold_case(&sanitized);
    let Ok(entries) = std::fs::read_dir(projects) else {
        return found;
    };
    let mut candidates: Vec<(String, PathBuf)> = entries
        .flatten()
        .filter_map(|entry| {
            let name = fold_case(&entry.file_name().to_string_lossy());
            (name.starts_with(&prefix) && name != exact_name).then(|| (name, entry.path()))
        })
        .filter(|(_, path)| path.is_dir())
        .collect();
    candidates.sort();
    found.extend(
        candidates
            .into_iter()
            .map(|(_, path)| path)
            .filter(|path| dir_belongs_to_project(path, project_path)),
    );
    found
}

/// [`find_project_dirs_in`] under the projects directory of the
/// environment.
pub(crate) fn find_project_dirs(project_path: &str) -> Vec<PathBuf> {
    projects_dir(None)
        .map(|projects| find_project_dirs_in(&projects, project_path))
        .unwrap_or_default()
}

/// Whether a transcript of `project_dir` records `project_path`.
///
/// Each `.jsonl` file in the directory is read in turn; one that is
/// unreadable or records no path is passed over. The recorded path is
/// normalized to NFC, sanitized without the 200-unit cut, and compared
/// with the sanitized project path, without case on Windows only. A
/// directory with no recorded path does not belong to the project.
fn dir_belongs_to_project(project_dir: &Path, project_path: &str) -> bool {
    let wanted = fold_case(&full_sanitize(project_path));
    let Ok(entries) = std::fs::read_dir(project_dir) else {
        return false;
    };
    entries
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| {
            path.extension()
                .is_some_and(|extension| extension == "jsonl")
                && path.is_file()
        })
        .filter_map(|path| read_session_project_path(&path))
        .any(|cwd| fold_case(&full_sanitize(&nfc(&cwd))) == wanted)
}

/// The project path a transcript was written under, when it records one.
///
/// That is the `relocatedCwd` of the last `relocated` entry in the last
/// 64 KiB (the CLI's `/cd` leaves the first path on earlier entries),
/// otherwise the first top-level string `cwd`, scanning the file line by
/// line: a long first prompt can push that line past the first 64 KiB.
/// Only top-level keys count, because tool inputs and results nest
/// objects that can hold the same keys earlier in the line.
///
/// Differs from the CLI, which looks for `cwd` in the first 64 KiB only,
/// and follows the reading rule of upstream's
/// `origin/fix/long-path-session-dirs` (`ef7e096`), which finds every
/// directory the CLI finds.
fn read_session_project_path(path: &Path) -> Option<String> {
    use std::io::BufRead as _;

    let lite = read_session_lite(path)?;
    let relocated = lite
        .tail
        .split('\n')
        .rev()
        .filter(|line| line.contains("\"relocatedCwd\""))
        .find_map(|line| {
            let entry = parse_entry(line.as_bytes())?;
            (entry.get("type").and_then(Value::as_str) == Some("relocated"))
                .then(|| entry.get("relocatedCwd")?.as_str().map(str::to_owned))
                .flatten()
        });
    if relocated.is_some() {
        return relocated;
    }
    let mut reader = std::io::BufReader::new(std::fs::File::open(path).ok()?);
    let mut line = Vec::new();
    loop {
        line.clear();
        if reader.read_until(b'\n', &mut line).ok()? == 0 {
            return None;
        }
        if !contains(&line, b"\"cwd\"") {
            continue;
        }
        if let Some(cwd) =
            parse_entry(&line).and_then(|entry| entry.get("cwd")?.as_str().map(str::to_owned))
        {
            return Some(cwd);
        }
    }
}

/// One transcript line as a JSON object, or `None` when it is not one.
fn parse_entry(line: &[u8]) -> Option<Map<String, Value>> {
    match crate::transport::framing::parse_json(&String::from_utf8_lossy(line)) {
        Ok(Value::Object(entry)) => Some(entry),
        _ => None,
    }
}

fn contains(haystack: &[u8], needle: &[u8]) -> bool {
    haystack
        .windows(needle.len())
        .any(|window| window == needle)
}

/// The directories directly under `directory`, in the order of the
/// filesystem. An unreadable directory has none.
pub(crate) fn subdirectories(directory: &Path) -> Option<Vec<PathBuf>> {
    let entries = std::fs::read_dir(directory).ok()?;
    Some(
        entries
            .flatten()
            .map(|entry| entry.path())
            .filter(|path| path.is_dir())
            .collect(),
    )
}

/// The worktree paths of the git repository holding `cwd`, normalized to
/// NFC. Empty when git is missing, fails, or takes more than 5 s.
pub(crate) fn worktree_paths(cwd: &str) -> Vec<String> {
    let Some(output) = git_worktree_list(cwd) else {
        return Vec::new();
    };
    output
        .split('\n')
        .filter_map(|line| line.strip_prefix("worktree "))
        .map(nfc)
        .collect()
}

fn git_worktree_list(cwd: &str) -> Option<String> {
    let mut command = Command::new("git");
    command
        .args(["worktree", "list", "--porcelain"])
        .current_dir(cwd);
    run_with_limit(command, WORKTREE_LIST_LIMIT)
}

/// Runs a command and returns its output when it succeeds within `limit`.
/// A command still running at the limit is killed, and an output that a
/// process it started keeps open past the limit is given up: the thread
/// that reads it is left to end when that process closes it.
pub(crate) fn run_with_limit(mut command: Command, limit: Duration) -> Option<String> {
    command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    hide_console_window(&mut command);
    let mut child = command.spawn().ok()?;
    let mut stdout = child.stdout.take()?;
    let (sender, receiver) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let mut buffer = Vec::new();
        let read = std::io::Read::read_to_end(&mut stdout, &mut buffer).map(|_| buffer);
        let _ = sender.send(read);
    });
    let deadline = Instant::now() + limit;
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if Instant::now() < deadline => std::thread::sleep(WORKTREE_POLL_INTERVAL),
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return None;
            }
        }
    };
    let output = receiver
        .recv_timeout(deadline.saturating_duration_since(Instant::now()))
        .ok()?
        .ok()?;
    if !status.success() || output.is_empty() {
        return None;
    }
    Some(String::from_utf8_lossy(&output).into_owned())
}

#[cfg(windows)]
fn hide_console_window(command: &mut Command) {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    command.creation_flags(CREATE_NO_WINDOW);
}

#[cfg(not(windows))]
fn hide_console_window(_command: &mut Command) {}

/// The [`SessionKey::project_key`](crate::SessionKey) of a directory, by
/// default the current working directory.
///
/// It is the name the CLI gives the project directory of that path: the
/// real path, normalized to NFC, with every character outside
/// `[a-zA-Z0-9]` replaced by `-`, and for a name over 200 UTF-16 code
/// units, cut and suffixed with a hash. Keys therefore match between local
/// transcripts and mirrored ones.
#[must_use]
pub fn project_key_for_directory(directory: Option<&Path>) -> String {
    sanitize_path(&canonicalize_path(directory.unwrap_or(Path::new("."))))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn without_a_config_dir_in_the_options_the_projects_dir_is_the_one_of_the_process() {
        let of_the_process = config_home_dir().map(|directory| directory.join("projects"));
        assert!(of_the_process.is_some());
        let mut empty = IndexMap::new();
        assert_eq!(projects_dir(None), of_the_process);
        assert_eq!(projects_dir(Some(&empty)), of_the_process);
        empty.insert(CONFIG_DIR_VARIABLE.to_owned(), String::new());
        assert_eq!(projects_dir(Some(&empty)), of_the_process);
        let mut set = IndexMap::new();
        set.insert(CONFIG_DIR_VARIABLE.to_owned(), "/options/config".to_owned());
        assert_eq!(
            projects_dir(Some(&set)),
            Some(PathBuf::from("/options/config").join("projects"))
        );
    }

    #[test]
    fn the_empty_directory_has_the_project_key_of_the_current_directory() {
        assert_eq!(
            project_key_for_directory(Some(Path::new(""))),
            project_key_for_directory(None)
        );
        assert_ne!(project_key_for_directory(None), "");
    }

    #[test]
    fn hash_matches_the_javascript_reference() {
        assert_eq!(simple_hash(""), "0");
        assert_eq!(simple_hash("a"), "2p");
        assert_eq!(simple_hash("hello"), "1n1e4y");
        assert_eq!(
            simple_hash("/Users/me/project"),
            simple_hash("/Users/me/project")
        );
    }

    #[test]
    fn hash_takes_the_absolute_value_of_the_minimum() {
        assert_eq!(to_base36(u64::from(i32::MIN.unsigned_abs())), "zik0zk");
    }

    #[test]
    fn sanitize_replaces_every_unit_outside_ascii_alphanumerics() {
        assert_eq!(
            sanitize_path("/Users/me/my project"),
            "-Users-me-my-project"
        );
        assert_eq!(sanitize_path("/tmp/é"), "-tmp--");
        assert_eq!(sanitize_path("/tmp/😀"), "-tmp---");
    }

    #[test]
    fn long_names_are_cut_at_200_units_and_hashed_over_the_original() {
        let long = format!("/{}", "x".repeat(250));
        let sanitized = sanitize_path(&long);
        assert_eq!(
            sanitized,
            format!("-{}-{}", "x".repeat(199), simple_hash(&long))
        );
        let exactly = "y".repeat(200);
        assert_eq!(sanitize_path(&exactly), exactly);
    }

    #[test]
    fn units_outside_the_basic_plane_count_twice_toward_the_limit() {
        let name = format!("{}😀", "a".repeat(199));
        let sanitized = sanitize_path(&name);
        assert!(sanitized.starts_with(&format!("{}-", "a".repeat(199))));
        assert_eq!(sanitized.len(), 201 + simple_hash(&name).len());
    }

    #[test]
    fn names_match_the_directories_created_by_cli_2_1_325() {
        let base = r"C:\Users\Arthur\AppData\Local\Temp\.tmpqNYwoX";
        assert_eq!(
            sanitize_path(&format!(r"{base}\ascii-case")),
            "C--Users-Arthur-AppData-Local-Temp--tmpqNYwoX-ascii-case"
        );
        assert_eq!(
            sanitize_path(&format!("{base}\\emoji-\u{1F600}-case")),
            "C--Users-Arthur-AppData-Local-Temp--tmpqNYwoX-emoji----case"
        );
        let long = format!(r"{base}\long{}", r"\nested-directory-segment".repeat(8));
        assert_eq!(long.encode_utf16().count(), 250);
        assert_eq!(
            sanitize_path(&long),
            format!(
                "C--Users-Arthur-AppData-Local-Temp--tmpqNYwoX-long{}-u9687a",
                "-nested-directory-segment".repeat(6)
            )
        );
    }

    #[test]
    fn paths_are_normalized_to_nfc_before_sanitizing() {
        let decomposed = std::env::temp_dir().join("cafe\u{301}-missing-dir");
        let canonical = canonicalize_path(&decomposed);
        assert!(canonical.ends_with("caf\u{e9}-missing-dir"), "{canonical}");
        assert!(project_key_for_directory(Some(&decomposed)).ends_with("caf--missing-dir"));
    }

    #[test]
    fn a_missing_path_resolves_its_existing_ancestor() {
        let root = tempfile::tempdir().unwrap();
        let real = canonicalize_path(root.path());
        let missing = root.path().join("not").join("there");
        assert_eq!(
            PathBuf::from(canonicalize_path(&missing)),
            PathBuf::from(&real).join("not").join("there")
        );
        #[cfg(unix)]
        {
            let target = root.path().join("target");
            std::fs::create_dir(&target).unwrap();
            let link = root.path().join("link");
            std::os::unix::fs::symlink(&target, &link).unwrap();
            assert_eq!(
                PathBuf::from(canonicalize_path(&link.join("missing"))),
                PathBuf::from(&real).join("target").join("missing")
            );
        }
    }

    #[test]
    fn an_empty_path_is_the_current_directory() {
        let current = canonicalize_path(&std::env::current_dir().unwrap());
        assert_eq!(canonicalize_path(Path::new("")), current);
        assert_eq!(
            project_key_for_directory(Some(Path::new(""))),
            sanitize_path(&current)
        );
        assert_eq!(
            project_key_for_directory(Some(Path::new(""))),
            project_key_for_directory(None)
        );
    }

    #[test]
    fn dot_segments_in_a_missing_tail_are_resolved() {
        let root = tempfile::tempdir().unwrap();
        let real = PathBuf::from(canonicalize_path(root.path()));
        let missing = root.path().join("nope-x");
        assert_eq!(
            PathBuf::from(canonicalize_path(&missing.join("..").join("other"))),
            real.join("other")
        );
        assert_eq!(
            PathBuf::from(canonicalize_path(&missing.join(".").join("deeper"))),
            real.join("nope-x").join("deeper")
        );
        assert_eq!(
            PathBuf::from(canonicalize_path(
                &missing.join("a").join("..").join("..").join("b")
            )),
            real.join("b")
        );
        #[cfg(unix)]
        {
            let target = root.path().join("target");
            std::fs::create_dir(&target).unwrap();
            std::os::unix::fs::symlink(&target, root.path().join("link")).unwrap();
            assert_eq!(
                PathBuf::from(canonicalize_path(
                    &missing.join("..").join("link").join("missing")
                )),
                real.join("target").join("missing"),
                "a link reached again through `..` is resolved"
            );
        }
    }

    #[test]
    fn verbatim_prefixes_are_stripped() {
        assert_eq!(
            strip_verbatim_prefix(PathBuf::from(r"\\?\C:\dev\x")),
            PathBuf::from(r"C:\dev\x")
        );
        assert_eq!(
            strip_verbatim_prefix(PathBuf::from(r"\\?\UNC\server\share")),
            PathBuf::from(r"\\server\share")
        );
    }

    fn long_path(leaf: &str) -> String {
        format!("/{}/{leaf}", "x".repeat(210))
    }

    /// A directory named as an older CLI build names `project_path`: the
    /// 200-unit prefix and a hash suffix of its own.
    fn foreign_dir(projects: &Path, project_path: &str, suffix: &str) -> PathBuf {
        let sanitized = sanitize_path(project_path);
        assert!(sanitized.len() > MAX_SANITIZED_LENGTH);
        let directory = projects.join(format!("{}-{suffix}", &sanitized[..MAX_SANITIZED_LENGTH]));
        std::fs::create_dir_all(&directory).unwrap();
        directory
    }

    fn write_transcript(directory: &Path, name: &str, lines: &[serde_json::Value]) {
        let text: String = lines.iter().map(|line| format!("{line}\n")).collect();
        std::fs::write(directory.join(name), text).unwrap();
    }

    fn recording(directory: &Path, cwd: &str) {
        write_transcript(
            directory,
            "s.jsonl",
            &[serde_json::json!({"type": "user", "message": {"content": "hi"}, "cwd": cwd})],
        );
    }

    #[test]
    fn prefix_fallback_finds_a_directory_with_another_hash() {
        let root = tempfile::tempdir().unwrap();
        let long = format!("/{}", "z".repeat(240));
        let other = foreign_dir(root.path(), &long, "otherhash");
        recording(&other, &long);
        assert_eq!(find_project_dirs_in(root.path(), &long), [other]);
        assert!(find_project_dirs_in(root.path(), "/short").is_empty());
    }

    #[test]
    fn an_empty_fallback_directory_is_refused() {
        let root = tempfile::tempdir().unwrap();
        let long = format!("/{}", "z".repeat(240));
        foreign_dir(root.path(), &long, "otherhash");
        assert!(find_project_dirs_in(root.path(), &long).is_empty());
    }

    #[test]
    fn the_exact_directory_comes_first_without_reading_its_transcripts() {
        let root = tempfile::tempdir().unwrap();
        let alpha = long_path("alpha");
        let exact = root.path().join(sanitize_path(&alpha));
        std::fs::create_dir(&exact).unwrap();
        write_transcript(
            &exact,
            "s.jsonl",
            &[serde_json::json!({"cwd": "/elsewhere"})],
        );
        let other = foreign_dir(root.path(), &alpha, "bunh4sh");
        recording(&other, &alpha);
        assert_eq!(find_project_dirs_in(root.path(), &alpha), [exact, other]);

        let short = root.path().join(sanitize_path("/short"));
        std::fs::create_dir(&short).unwrap();
        assert_eq!(find_project_dirs_in(root.path(), "/short"), [short]);
    }

    #[test]
    fn a_short_path_without_its_exact_directory_has_none() {
        let root = tempfile::tempdir().unwrap();
        let sibling = root.path().join("-short-other");
        std::fs::create_dir(&sibling).unwrap();
        recording(&sibling, "/short");
        assert!(find_project_dirs_in(root.path(), "/short").is_empty());
    }

    #[test]
    fn two_long_paths_sharing_the_prefix_resolve_to_their_own_directories() {
        let root = tempfile::tempdir().unwrap();
        let (alpha, beta) = (long_path("alpha"), long_path("beta"));
        assert_eq!(
            sanitize_path(&alpha)[..MAX_SANITIZED_LENGTH],
            sanitize_path(&beta)[..MAX_SANITIZED_LENGTH]
        );
        let alpha_dir = foreign_dir(root.path(), &alpha, "bunaaa");
        let beta_dir = foreign_dir(root.path(), &beta, "bunbbb");
        recording(&alpha_dir, &alpha);
        recording(&beta_dir, &beta);
        assert_eq!(find_project_dirs_in(root.path(), &alpha), [alpha_dir]);
        assert_eq!(find_project_dirs_in(root.path(), &beta), [beta_dir]);
    }

    #[test]
    fn a_relocated_stamp_outranks_a_stale_first_cwd() {
        let root = tempfile::tempdir().unwrap();
        let alpha = long_path("alpha");
        let directory = foreign_dir(root.path(), &alpha, "bunh4sh");
        write_transcript(
            &directory,
            "s.jsonl",
            &[
                serde_json::json!({"type": "user", "cwd": "/somewhere/else"}),
                serde_json::json!({"type": "relocated", "relocatedCwd": alpha}),
            ],
        );
        assert_eq!(find_project_dirs_in(root.path(), &alpha), [directory]);
        assert!(find_project_dirs_in(root.path(), "/somewhere/else").is_empty());
    }

    #[test]
    fn a_relocated_stamp_or_cwd_nested_in_a_tool_payload_does_not_count() {
        let root = tempfile::tempdir().unwrap();
        let (alpha, beta) = (long_path("alpha"), long_path("beta"));
        let directory = foreign_dir(root.path(), &alpha, "bunh4sh");
        write_transcript(
            &directory,
            "stamp.jsonl",
            &[
                serde_json::json!({"type": "user", "cwd": alpha}),
                serde_json::json!({"type": "assistant", "message": {"content": [
                    {"type": "tool_use", "input": {"type": "relocated", "relocatedCwd": beta}}
                ]}}),
            ],
        );
        assert!(find_project_dirs_in(root.path(), &beta).is_empty());
        assert_eq!(
            find_project_dirs_in(root.path(), &alpha),
            std::slice::from_ref(&directory)
        );

        std::fs::remove_file(directory.join("stamp.jsonl")).unwrap();
        write_transcript(
            &directory,
            "nested.jsonl",
            &[
                serde_json::json!({"type": "summary", "toolUseResult": {"cwd": beta}}),
                serde_json::json!({"type": "user", "toolUseResult": {"cwd": beta}, "cwd": alpha}),
            ],
        );
        assert!(find_project_dirs_in(root.path(), &beta).is_empty());
        assert_eq!(
            find_project_dirs_in(root.path(), &alpha),
            std::slice::from_ref(&directory)
        );

        std::fs::remove_file(directory.join("nested.jsonl")).unwrap();
        write_transcript(
            &directory,
            "only-nested.jsonl",
            &[serde_json::json!({"type": "user", "toolUseResult": {"cwd": alpha}})],
        );
        assert!(find_project_dirs_in(root.path(), &alpha).is_empty());
    }

    #[test]
    fn a_first_cwd_past_the_first_64_kib_still_verifies() {
        let root = tempfile::tempdir().unwrap();
        let (alpha, beta) = (long_path("alpha"), long_path("beta"));
        let directory = foreign_dir(root.path(), &alpha, "bunh4sh");
        write_transcript(
            &directory,
            "s.jsonl",
            &[
                serde_json::json!({"type": "user", "message": {"content": "x".repeat(100_000)}, "cwd": alpha}),
                serde_json::json!({"type": "user", "cwd": beta}),
            ],
        );
        assert_eq!(find_project_dirs_in(root.path(), &alpha), [directory]);
        assert!(
            find_project_dirs_in(root.path(), &beta).is_empty(),
            "scanning stops at the first top-level cwd"
        );
    }

    #[test]
    fn a_directory_whose_transcripts_record_no_path_is_refused() {
        let root = tempfile::tempdir().unwrap();
        let alpha = long_path("alpha");
        let directory = foreign_dir(root.path(), &alpha, "bunh4sh");
        write_transcript(
            &directory,
            "s.jsonl",
            &[serde_json::json!({"type": "user", "message": {"content": "hi"}})],
        );
        std::fs::write(directory.join("empty.jsonl"), "").unwrap();
        assert!(find_project_dirs_in(root.path(), &alpha).is_empty());
    }

    #[test]
    fn an_unparseable_or_unreadable_transcript_is_passed_over() {
        let root = tempfile::tempdir().unwrap();
        let alpha = long_path("alpha");
        let directory = foreign_dir(root.path(), &alpha, "bunh4sh");
        std::fs::write(
            directory.join("a-broken.jsonl"),
            format!("{{\"cwd\":{}\n", "[".repeat(200_000)),
        )
        .unwrap();
        std::fs::create_dir(directory.join("b-dir.jsonl")).unwrap();
        recording(&directory, &alpha);
        assert_eq!(find_project_dirs_in(root.path(), &alpha), [directory]);
    }

    #[test]
    fn verified_prefix_directories_follow_the_exact_one_sorted_by_name() {
        let root = tempfile::tempdir().unwrap();
        let alpha = long_path("alpha");
        let exact = root.path().join(sanitize_path(&alpha));
        std::fs::create_dir(&exact).unwrap();
        let upper = foreign_dir(root.path(), &alpha, "Bbb");
        let lower = foreign_dir(root.path(), &alpha, "aaa");
        recording(&upper, &alpha);
        recording(&lower, &alpha);
        let expected = if cfg!(windows) {
            [exact, lower, upper]
        } else {
            [exact, upper, lower]
        };
        assert_eq!(find_project_dirs_in(root.path(), &alpha), expected);
    }

    #[test]
    fn a_recorded_cwd_is_normalized_to_nfc_before_the_full_compare() {
        let root = tempfile::tempdir().unwrap();
        let composed = long_path("caf\u{e9}");
        let decomposed = long_path("cafe\u{301}");
        assert_ne!(full_sanitize(&composed), full_sanitize(&decomposed));
        let directory = foreign_dir(root.path(), &composed, "bunh4sh");
        recording(&directory, &decomposed);
        assert_eq!(find_project_dirs_in(root.path(), &composed), [directory]);

        let truncated = format!("{}-", &sanitize_path(&composed)[..MAX_SANITIZED_LENGTH]);
        let other = root.path().join(format!("{truncated}zzz"));
        std::fs::create_dir(&other).unwrap();
        recording(&other, &long_path("cafe"));
        assert!(!find_project_dirs_in(root.path(), &composed).contains(&other));
    }

    #[cfg(windows)]
    #[test]
    fn the_compare_ignores_case_on_windows() {
        let root = tempfile::tempdir().unwrap();
        let alpha = long_path("alpha");
        let directory = foreign_dir(root.path(), &alpha, "bunh4sh");
        recording(&directory, &long_path("ALPHA"));
        assert_eq!(find_project_dirs_in(root.path(), &alpha), [directory]);
    }

    #[cfg(not(windows))]
    #[test]
    fn the_compare_keeps_case_off_windows() {
        let root = tempfile::tempdir().unwrap();
        let alpha = long_path("alpha");
        let directory = foreign_dir(root.path(), &alpha, "bunh4sh");
        recording(&directory, &long_path("ALPHA"));
        assert!(find_project_dirs_in(root.path(), &alpha).is_empty());
    }

    #[test]
    fn a_command_past_its_limit_is_killed_and_gives_nothing() {
        let mut command = if cfg!(windows) {
            let mut command = Command::new("ping");
            command.args(["-n", "30", "127.0.0.1"]);
            command
        } else {
            let mut command = Command::new("sleep");
            command.arg("30");
            command
        };
        command.current_dir(".");
        let started = Instant::now();
        assert_eq!(run_with_limit(command, Duration::from_millis(200)), None);
        assert!(started.elapsed() < Duration::from_secs(10));
    }

    #[cfg(unix)]
    #[test]
    fn an_output_a_background_process_keeps_open_is_given_up_at_the_limit() {
        let mut command = Command::new("sh");
        command.args(["-c", "echo hi; sleep 6 &"]);
        let started = Instant::now();
        assert_eq!(run_with_limit(command, Duration::from_secs(1)), None);
        assert!(
            started.elapsed() < Duration::from_secs(4),
            "{:?}",
            started.elapsed()
        );
    }

    #[test]
    fn a_missing_program_gives_nothing() {
        let command = Command::new("definitely-not-a-git-binary-4f1c");
        assert_eq!(run_with_limit(command, Duration::from_secs(1)), None);
        assert!(worktree_paths(&std::env::temp_dir().to_string_lossy()).len() <= 1);
    }

    #[test]
    fn env_override_wins_for_the_projects_directory() {
        let mut env = IndexMap::new();
        env.insert(CONFIG_DIR_VARIABLE.to_owned(), "/custom/dir".to_owned());
        assert_eq!(
            projects_dir(Some(&env)),
            Some(PathBuf::from("/custom/dir").join("projects"))
        );
    }

    #[cfg(unix)]
    #[test]
    fn a_config_dir_that_is_not_utf8_is_used_byte_for_byte() {
        use std::os::unix::ffi::OsStringExt as _;
        let raw = OsString::from_vec(b"/data/caf\xe9".to_vec());
        assert_eq!(
            config_home_dir_from(Some(raw.clone()), Some(PathBuf::from("/home/u"))),
            Some(PathBuf::from(raw))
        );
    }

    #[test]
    fn without_the_variable_or_a_home_there_is_no_config_dir() {
        assert_eq!(config_home_dir_from(None, None), None);
        assert_eq!(config_home_dir_from(Some(OsString::new()), None), None);
        assert_eq!(
            config_home_dir_from(None, Some(PathBuf::from("/home/u"))),
            Some(PathBuf::from("/home/u/.claude"))
        );
        assert_eq!(
            config_home_dir_from(Some(OsString::from("/cfg")), None),
            Some(PathBuf::from("/cfg"))
        );
    }
}
