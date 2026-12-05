//! Operating-system calls that keep the CLI process, or with
//! [`ProcessScope::Tree`](crate::ProcessScope::Tree) its process tree,
//! under control, and the user database lookups they and the resume need.
//!
//! This is the only module of the crate allowed to contain `unsafe` code.
//! Every `unsafe` block is one of these:
//!
//! - a direct call to an operating-system function whose arguments are
//!   plain integers, handles, C strings, or buffers owned by this module,
//!   or the read of a user database entry that such a call filled in,
//!   while its buffer is alive;
//! - the registration of a `pre_exec` closure, which runs in the forked
//!   child before `exec` and calls only async-signal-safe functions;
//! - the registration with `atexit` of a function of this module that
//!   takes no argument and never blocks;
//! - on Windows, taking ownership of a handle the system just returned
//!   (`OwnedHandle::from_raw_handle`), which nothing else holds.

#![allow(unsafe_code)]

#[cfg(all(unix, any(target_os = "macos", test)))]
pub(crate) use imp::current_user_name;
#[cfg(unix)]
pub(crate) use imp::may_execute;
#[cfg(any(target_os = "linux", target_os = "macos"))]
pub(crate) use imp::system_search_path;
pub(crate) use imp::{ProcessTree, prepare, run_as_user};

/// The Unix calls.
///
/// With [`ProcessScope::Child`](crate::ProcessScope::Child), the default,
/// they follow both references: the CLI is spawned with no new session or
/// group (Python `subprocess_cli.py:828-836`, `anyio.open_process`;
/// TypeScript, no `detached`), `close()` signals the CLI alone
/// (`subprocess_cli.py:984-1001`; TypeScript's `kill("SIGTERM")`, then
/// `kill("SIGKILL")`), and the exit hook sends `SIGTERM` to each live CLI
/// (`subprocess_cli.py:68-82`; TypeScript's exit handler). With
/// [`ProcessScope::Tree`](crate::ProcessScope::Tree) the CLI leads its own
/// process group, every signal goes to the group, and on Linux it gets the
/// parent-death signal: no reference does either.
#[cfg(unix)]
mod imp {
    use std::ffi::CString;
    use std::io;
    use std::mem::MaybeUninit;

    use tokio::process::{Child, Command};

    use crate::types::ProcessScope;

    const FIRST_SIGNALABLE_GROUP: libc::pid_t = 2;
    const USER_LOOKUP_BUFFER_START: usize = 1024;
    const USER_LOOKUP_BUFFER_LIMIT: usize = 1024 * 1024;

    /// Makes the child run as the named user: its user id, its primary
    /// group, and its supplementary groups, as `sudo -u` or a login gives
    /// them. The user and its groups are looked up in the databases here,
    /// before the fork; nothing is spawned.
    ///
    /// The standard library switches the user before the closures of
    /// `pre_exec` run and clears the supplementary groups of a privileged
    /// parent, so the child would lose groups such as `docker`. The switch
    /// is made in one closure instead, registered before the others of the
    /// crate so the parent-death signal is armed after it (Linux clears
    /// that signal when the credentials change): `setgroups`, then
    /// `setgid`, then `setuid` (see [`switch_user`]).
    pub(crate) fn run_as_user(command: &mut Command, user: &str) -> io::Result<()> {
        let (user_id, group_id) = user_ids(user)?;
        let name = CString::new(user).map_err(|_| {
            io::Error::new(io::ErrorKind::InvalidInput, format!("unknown user: {user}"))
        })?;
        let groups = within_group_limit(supplementary_groups(&name, group_id)?, group_limit());
        unsafe {
            command.pre_exec(move || switch_user(user_id, group_id, &groups));
        }
        Ok(())
    }

    /// Runs in the forked child before `exec`. It only calls `setgroups`,
    /// `getuid`, `getgid`, `setgid`, and `setuid`, which are
    /// async-signal-safe, reads a list built before the fork, and
    /// allocates nothing.
    ///
    /// `setgroups` is always tried, so a parent with the capability to set
    /// groups but not root uses it too. It may only be refused (`EPERM`)
    /// when the child keeps the user and group it already has: a parent
    /// able to change the identity but not the groups would otherwise hand
    /// its own groups to another user, so the spawn fails instead.
    fn switch_user(
        user_id: libc::uid_t,
        group_id: libc::gid_t,
        groups: &[libc::gid_t],
    ) -> io::Result<()> {
        if unsafe { libc::setgroups(groups.len() as _, groups.as_ptr()) } != 0 {
            let error = io::Error::last_os_error();
            let same_identity =
                unsafe { libc::getuid() } == user_id && unsafe { libc::getgid() } == group_id;
            if error.raw_os_error() != Some(libc::EPERM) || !same_identity {
                return Err(error);
            }
        }
        if unsafe { libc::setgid(group_id) } != 0 {
            return Err(io::Error::last_os_error());
        }
        if unsafe { libc::setuid(user_id) } != 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(())
    }

    /// The most supplementary groups a process may hold, `NGROUPS_MAX` as
    /// the system reports it: 16 on macOS, 65536 on Linux. No limit when
    /// the system reports none.
    fn group_limit() -> usize {
        let limit = unsafe { libc::sysconf(libc::_SC_NGROUPS_MAX) };
        usize::try_from(limit)
            .ok()
            .filter(|&limit| limit > 0)
            .unwrap_or(usize::MAX)
    }

    /// The first `limit` groups of the list, the primary group first as
    /// `getgrouplist` puts it. `setgroups` refuses a longer list with
    /// `EINVAL`, and a user on macOS often belongs to more than the 16
    /// groups a process may hold there, so the list is cut as a login keeps
    /// it rather than failing the spawn.
    fn within_group_limit(mut groups: Vec<libc::gid_t>, limit: usize) -> Vec<libc::gid_t> {
        groups.truncate(limit);
        groups
    }

    /// The groups of a user, its primary group included, from the group
    /// database with `getgrouplist`, growing the list until it fits. The
    /// name and the list outlive each call.
    pub(crate) fn supplementary_groups(
        name: &std::ffi::CStr,
        group_id: libc::gid_t,
    ) -> io::Result<Vec<libc::gid_t>> {
        let mut capacity: usize = 64;
        loop {
            let mut groups: Vec<libc::gid_t> = vec![0; capacity];
            let mut count = libc::c_int::try_from(capacity).unwrap_or(libc::c_int::MAX);
            let status = unsafe {
                libc::getgrouplist(
                    name.as_ptr(),
                    group_id as _,
                    groups.as_mut_ptr().cast(),
                    &raw mut count,
                )
            };
            let filled = usize::try_from(count).unwrap_or(0);
            if status >= 0 && filled <= capacity {
                groups.truncate(filled);
                return Ok(groups);
            }
            if capacity >= USER_LOOKUP_BUFFER_LIMIT {
                return Err(io::Error::other("the user belongs to too many groups"));
            }
            capacity = (capacity * 2).max(filled);
        }
    }

    /// Looks a name up in the user database with `getpwnam_r`; the name
    /// outlives the call.
    fn user_ids(user: &str) -> io::Result<(libc::uid_t, libc::gid_t)> {
        let unknown =
            || io::Error::new(io::ErrorKind::InvalidInput, format!("unknown user: {user}"));
        let name = CString::new(user).map_err(|_| unknown())?;
        let ids = lookup_user(
            |entry, buffer, length, found| unsafe {
                libc::getpwnam_r(name.as_ptr(), entry, buffer, length, found)
            },
            |entry| (entry.pw_uid, entry.pw_gid),
        )?;
        ids.ok_or_else(unknown)
    }

    /// The login name of the user this process runs as, from the user
    /// database (`getpwuid_r` on `getuid`), as Python's `getpass.getuser`
    /// finds it when no variable names the user. `None` when the database
    /// has no entry for the user id or the name is not UTF-8.
    #[cfg(any(target_os = "macos", test))]
    pub(crate) fn current_user_name() -> Option<String> {
        let user_id = unsafe { libc::getuid() };
        let name = lookup_user(
            |entry, buffer, length, found| unsafe {
                libc::getpwuid_r(user_id, entry, buffer, length, found)
            },
            |entry| {
                if entry.pw_name.is_null() {
                    return None;
                }
                let name = unsafe { std::ffi::CStr::from_ptr(entry.pw_name) };
                name.to_str().ok().map(str::to_owned)
            },
        );
        name.ok().flatten().flatten()
    }

    /// Runs one `getpw*_r` call with an entry and a buffer that both live
    /// until `read` returns, growing the buffer on `ERANGE`. The entry is
    /// read only when the system reports a match, which is when it has been
    /// filled in, and its strings point into the buffer, so `read` copies
    /// what it keeps. `Ok(None)` when the database has no match.
    fn lookup_user<T>(
        call: impl Fn(
            *mut libc::passwd,
            *mut libc::c_char,
            libc::size_t,
            *mut *mut libc::passwd,
        ) -> libc::c_int,
        read: impl FnOnce(&libc::passwd) -> T,
    ) -> io::Result<Option<T>> {
        let mut buffer: Vec<libc::c_char> = vec![0; USER_LOOKUP_BUFFER_START];
        loop {
            let mut entry = MaybeUninit::<libc::passwd>::uninit();
            let mut found: *mut libc::passwd = std::ptr::null_mut();
            let status = call(
                entry.as_mut_ptr(),
                buffer.as_mut_ptr(),
                buffer.len(),
                &raw mut found,
            );
            if status == libc::ERANGE && buffer.len() < USER_LOOKUP_BUFFER_LIMIT {
                buffer.resize(buffer.len() * 2, 0);
                continue;
            }
            if status != 0 {
                return Err(io::Error::from_raw_os_error(status));
            }
            if found.is_null() {
                return Ok(None);
            }
            let entry = unsafe { entry.assume_init() };
            return Ok(Some(read(&entry)));
        }
    }

    /// Whether this process may execute `path`, as `os.access(path, X_OK)`
    /// answers in Python's `shutil.which`: the kernel decides, with the
    /// real user and group ids, so a file whose only execute bit belongs
    /// to another user is refused. The path is copied into a C string that
    /// outlives the call.
    pub(crate) fn may_execute(path: &std::path::Path) -> bool {
        use std::os::unix::ffi::OsStrExt;

        let Ok(path) = CString::new(path.as_os_str().as_bytes()) else {
            return false;
        };
        unsafe { libc::access(path.as_ptr(), libc::X_OK) == 0 }
    }

    /// The search path of the system, `confstr(_CS_PATH)`, which Python's
    /// `shutil.which` searches when `PATH` is not set. The buffer is sized
    /// by a first call and outlives the second. `None` when the system
    /// gives none or it is not UTF-8.
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    pub(crate) fn system_search_path() -> Option<String> {
        let length = unsafe { libc::confstr(libc::_CS_PATH, std::ptr::null_mut(), 0) };
        if length == 0 {
            return None;
        }
        let mut buffer: Vec<u8> = vec![0; length];
        let written = unsafe { libc::confstr(libc::_CS_PATH, buffer.as_mut_ptr().cast(), length) };
        if written == 0 || written > length {
            return None;
        }
        buffer.truncate(written - 1);
        String::from_utf8(buffer).ok()
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[cfg(any(target_os = "linux", target_os = "macos"))]
        #[test]
        fn the_system_search_path_names_usr_bin() {
            let path = system_search_path().expect("the system has a search path");
            assert!(path.split(':').any(|entry| entry == "/usr/bin"), "{path}");
        }

        /// A member stopped by `SIGTTIN` (a tool that read the terminal)
        /// ends on the `SIGTERM` of a terminate, which a `SIGCONT` lets it
        /// handle, instead of waiting for the `SIGKILL`.
        #[cfg(target_os = "linux")]
        #[tokio::test]
        async fn a_stopped_member_of_the_group_ends_on_terminate() {
            let mut command = Command::new("sh");
            command.arg("-c").arg("kill -STOP $$; sleep 30");
            prepare(&mut command, ProcessScope::Tree);
            let mut child = command.spawn().unwrap();
            let tree = ProcessTree::attach(&child, ProcessScope::Tree);
            let pid = child.id().unwrap();
            let stopped = || {
                std::fs::read_to_string(format!("/proc/{pid}/stat"))
                    .ok()
                    .and_then(|stat| {
                        stat.rsplit_once(") ")
                            .map(|(_, rest)| rest.starts_with('T'))
                    })
                    .unwrap_or(false)
            };
            let deadline = tokio::time::Instant::now() + std::time::Duration::from_secs(5);
            while !stopped() {
                assert!(
                    tokio::time::Instant::now() < deadline,
                    "the child never stopped"
                );
                tokio::time::sleep(std::time::Duration::from_millis(10)).await;
            }
            tree.terminate(&mut child);
            let exited =
                tokio::time::timeout(std::time::Duration::from_secs(2), child.wait()).await;
            assert!(exited.is_ok(), "a stopped child ignored SIGTERM");
            tree.kill(&mut child);
        }

        #[tokio::test]
        async fn a_group_is_tracked_for_the_exit_hook_until_it_is_swept() {
            let mut command = Command::new("sleep");
            command.arg("30");
            prepare(&mut command, ProcessScope::Tree);
            let mut child = command.spawn().unwrap();
            let mut tree = ProcessTree::attach(&child, ProcessScope::Tree);
            let group = tree.target.unwrap();
            assert!(matches!(group, Target::Group(_)));
            assert!(exit_registry::tracked(group));
            tree.kill(&mut child);
            child.wait().await.unwrap();
            tree.sweep(std::time::Duration::from_millis(100));
            assert!(!exit_registry::tracked(group));
        }

        #[tokio::test]
        async fn a_child_is_tracked_by_its_process_id_until_it_is_swept() {
            let mut command = Command::new("sleep");
            command.arg("30");
            prepare(&mut command, ProcessScope::Child);
            let mut child = command.spawn().unwrap();
            let mut tree = ProcessTree::attach(&child, ProcessScope::Child);
            let target = tree.target.unwrap();
            let pid = libc::pid_t::try_from(child.id().unwrap()).unwrap();
            assert_eq!(target, Target::Process(pid));
            assert!(exit_registry::tracked(target));
            tree.kill(&mut child);
            child.wait().await.unwrap();
            tree.sweep(std::time::Duration::from_millis(100));
            assert!(!exit_registry::tracked(target));
        }

        #[test]
        fn the_groups_given_to_the_child_never_exceed_what_the_system_allows() {
            assert_eq!(within_group_limit(vec![20, 12, 61, 79], 2), [20, 12]);
            assert_eq!(within_group_limit(vec![20, 12], 16), [20, 12]);
            let limit = group_limit();
            assert!(limit >= 16, "{limit}");
            if cfg!(target_os = "macos") {
                assert_eq!(limit, 16);
            }
        }

        #[test]
        fn the_groups_of_a_user_are_the_ones_the_group_database_lists_for_it() {
            let name = current_user_name().expect("the user database has the test user");
            let (_, group_id) = user_ids(&name).unwrap();
            let c_name = CString::new(name.clone()).unwrap();
            let mut groups = supplementary_groups(&c_name, group_id).unwrap();
            groups.sort_unstable();
            groups.dedup();
            let listed = std::process::Command::new("id")
                .args(["-G", &name])
                .output()
                .unwrap();
            let mut expected: Vec<libc::gid_t> = String::from_utf8(listed.stdout)
                .unwrap()
                .split_whitespace()
                .map(|id| id.parse().unwrap())
                .collect();
            expected.sort_unstable();
            expected.dedup();
            assert_eq!(groups, expected);
            assert!(groups.contains(&group_id));
        }

        #[test]
        fn the_current_user_name_maps_back_to_the_current_user_id() {
            let name = current_user_name().expect("the user database has the test user");
            assert!(!name.is_empty());
            let (user_id, _) = user_ids(&name).unwrap();
            assert_eq!(user_id, unsafe { libc::getuid() });
        }
    }

    /// Prepares the command for `scope`.
    ///
    /// With [`ProcessScope::Child`] nothing changes, as the Python SDK
    /// (`subprocess_cli.py:828-836`, no new session or group) and the
    /// TypeScript SDK (no `detached`) start the CLI: it stays in the
    /// program's process group. With [`ProcessScope::Tree`] the child leads
    /// a new process group and, on Linux, the kernel sends it `SIGTERM`
    /// when the spawning thread dies.
    pub(crate) fn prepare(command: &mut Command, scope: ProcessScope) {
        if scope != ProcessScope::Tree {
            return;
        }
        command.process_group(0);
        #[cfg(target_os = "linux")]
        {
            let parent = std::process::id();
            unsafe {
                command.pre_exec(move || arm_parent_death_signal(parent));
            }
        }
    }

    /// Runs in the forked child before `exec`. It only calls `prctl` and
    /// `getppid`, which are async-signal-safe, and allocates nothing. The
    /// `getppid` comparison closes the window where the parent died between
    /// `fork` and `prctl`.
    #[cfg(target_os = "linux")]
    fn arm_parent_death_signal(parent: u32) -> std::io::Result<()> {
        let armed = unsafe { libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGTERM as libc::c_ulong) };
        if armed != 0 {
            return Err(std::io::Error::last_os_error());
        }
        let current_parent = unsafe { libc::getppid() };
        if u32::try_from(current_parent).ok() != Some(parent) {
            return Err(std::io::Error::from_raw_os_error(libc::ESRCH));
        }
        Ok(())
    }

    /// What the crate signals: the CLI process alone, or the process group
    /// it leads.
    #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
    pub(crate) enum Target {
        /// The CLI process, by its process id.
        Process(libc::pid_t),
        /// The process group the CLI leads, by its group id.
        Group(libc::pid_t),
    }

    impl Target {
        /// Sends `signal`, `0` only checking that the target still exists.
        /// False when nothing is left to signal.
        ///
        /// `SIGTERM` is followed by `SIGCONT`: a stopped process (a tool
        /// that read the terminal from a background group got `SIGTTIN`)
        /// keeps a `SIGTERM` pending until it runs again, so without it the
        /// target would wait out the whole grace and end on `SIGKILL`.
        fn signal(self, signal: libc::c_int) -> bool {
            let target = match self {
                Self::Process(process) => process,
                Self::Group(group) => -group,
            };
            let sent = unsafe { libc::kill(target, signal) == 0 };
            if sent && signal == libc::SIGTERM {
                unsafe {
                    libc::kill(target, libc::SIGCONT);
                }
            }
            sent
        }
    }

    /// The CLI process, or with [`ProcessScope::Tree`] the process group it
    /// leads.
    ///
    /// Dropping it before [`ProcessTree::sweep`] sends `SIGTERM` to the
    /// target. That happens when the supervisor is torn down early, such as
    /// when the program returns from `main` with a session still open: the
    /// CLI then writes the end of its transcript and exits, as on the
    /// `SIGTERM` the Python SDK sends at interpreter exit
    /// (`subprocess_cli.py:68-82`), instead of being killed in the middle
    /// of the write.
    ///
    /// With [`ProcessScope::Child`] only the CLI is signaled, as both
    /// references signal it (`subprocess_cli.py:984-1001`; TypeScript's
    /// `kill("SIGTERM")` then `kill("SIGKILL")`), and the processes it
    /// started are left to it. With [`ProcessScope::Tree`] the group is
    /// signaled, and swept once the CLI exits.
    #[derive(Debug)]
    pub(crate) struct ProcessTree {
        target: Option<Target>,
    }

    impl ProcessTree {
        pub(crate) fn attach(child: &Child, scope: ProcessScope) -> Self {
            let target = child
                .id()
                .and_then(|id| libc::pid_t::try_from(id).ok())
                .filter(|id| *id >= FIRST_SIGNALABLE_GROUP)
                .map(|id| match scope {
                    ProcessScope::Tree => Target::Group(id),
                    _ => Target::Process(id),
                });
            if let Some(target) = target {
                exit_registry::track(target);
            }
            Self { target }
        }

        pub(crate) fn terminate(&self, _child: &mut Child) {
            self.signal(libc::SIGTERM);
        }

        pub(crate) fn kill(&self, child: &mut Child) {
            if let Some(Target::Group(group)) = self.target {
                Target::Group(group).signal(libc::SIGKILL);
            }
            let _ = child.start_kill();
        }

        /// Forgets the CLI once it has exited and, with
        /// [`ProcessScope::Tree`], ends the processes left in its group:
        /// `SIGTERM` at once, then `SIGKILL` after `grace` to those still
        /// there, in a task of its own so that the exit of the child is
        /// reported without waiting. The group is polled every 50 ms and
        /// never signaled again once it is empty, so a group id the system
        /// reuses later is not touched.
        pub(crate) fn sweep(&mut self, grace: std::time::Duration) {
            let Some(target) = self.target.take() else {
                return;
            };
            exit_registry::untrack(target);
            if !matches!(target, Target::Group(_)) || !target.signal(libc::SIGTERM) {
                return;
            }
            tokio::spawn(async move {
                let deadline = tokio::time::Instant::now() + grace;
                while tokio::time::Instant::now() < deadline {
                    tokio::time::sleep(std::time::Duration::from_millis(50)).await;
                    if !target.signal(0) {
                        return;
                    }
                }
                target.signal(libc::SIGKILL);
            });
        }

        fn signal(&self, signal: libc::c_int) {
            if let Some(target) = self.target {
                target.signal(signal);
            }
        }
    }

    impl Drop for ProcessTree {
        fn drop(&mut self) {
            self.signal(libc::SIGTERM);
            if let Some(target) = self.target {
                exit_registry::untrack(target);
            }
        }
    }

    /// The CLI processes, or process groups, still alive, which get
    /// `SIGTERM` when the program exits through `exit` (returning from
    /// `main` or `std::process::exit`), as the `atexit` hook of the Python
    /// SDK signals its live children (`subprocess_cli.py:68-82`) and the
    /// TypeScript SDK its own at process exit. Destructors do not run on
    /// that path, so without it a CLI the program did not close would be
    /// orphaned, on macOS above all, which has no parent-death signal. An
    /// abort or a kill of the program runs no hook, as in both references.
    pub(crate) mod exit_registry {
        use std::collections::BTreeSet;
        use std::sync::{Mutex, Once, PoisonError, TryLockError};

        use super::Target;

        static LIVE: Mutex<BTreeSet<Target>> = Mutex::new(BTreeSet::new());
        static HOOK: Once = Once::new();

        /// Records a live target, installing the exit hook on first use.
        pub(crate) fn track(target: Target) {
            HOOK.call_once(|| unsafe {
                libc::atexit(end_live_targets);
            });
            LIVE.lock()
                .unwrap_or_else(PoisonError::into_inner)
                .insert(target);
        }

        /// Forgets a target that has ended or been signaled.
        pub(crate) fn untrack(target: Target) {
            LIVE.lock()
                .unwrap_or_else(PoisonError::into_inner)
                .remove(&target);
        }

        /// Whether a target is recorded.
        #[cfg(test)]
        pub(crate) fn tracked(target: Target) -> bool {
            LIVE.lock()
                .unwrap_or_else(PoisonError::into_inner)
                .contains(&target)
        }

        /// Runs at exit. It never blocks: when another thread holds the
        /// registry while the program exits, the targets are left to the
        /// parent-death signal where the scope and the system give one.
        extern "C" fn end_live_targets() {
            let live = match LIVE.try_lock() {
                Ok(live) => live,
                Err(TryLockError::Poisoned(poisoned)) => poisoned.into_inner(),
                Err(TryLockError::WouldBlock) => return,
            };
            for target in live.iter() {
                target.signal(libc::SIGTERM);
            }
        }
    }
}

/// The Windows calls.
///
/// With [`ProcessScope::Child`](crate::ProcessScope::Child), the default,
/// the CLI starts with no creation flag, as the Python SDK starts it
/// (`subprocess_cli.py:828-836`), so it shares the program's console and
/// console process group; `close()` terminates the CLI alone
/// (`subprocess_cli.py:984-1001`); and at program exit the CLI sees the end
/// of its input, which the TypeScript SDK gives it (`e.stdin.end()` in its
/// exit handler) and which Windows gives by closing the program's handles.
/// With [`ProcessScope::Tree`](crate::ProcessScope::Tree) it starts with
/// `CREATE_NO_WINDOW | CREATE_NEW_PROCESS_GROUP` in a kill-on-close Job
/// Object: no reference does either.
#[cfg(windows)]
mod imp {
    use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle, RawHandle};

    use tokio::process::{Child, Command};
    use windows_sys::Win32::System::JobObjects::{
        AssignProcessToJobObject, CreateJobObjectW, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
        JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JobObjectExtendedLimitInformation,
        SetInformationJobObject, TerminateJobObject,
    };

    use crate::cli::Platform;
    use crate::types::ProcessScope;

    const FORCED_EXIT_CODE: u32 = 1;

    /// Sets the creation flags of `scope`.
    ///
    /// With [`ProcessScope::Child`] there are none, as the Python SDK passes
    /// none (`subprocess_cli.py:828-836`): the CLI shares the program's
    /// console and console process group, so a Ctrl+C typed there reaches
    /// it. With [`ProcessScope::Tree`] the CLI gets no console window and
    /// leads its own console process group.
    pub(crate) fn prepare(command: &mut Command, scope: ProcessScope) {
        command.creation_flags(super::super::creation_flags(scope, Platform::Windows));
    }

    /// Running the child as another user is a Unix facility; Windows
    /// refuses it instead of ignoring the request.
    pub(crate) fn run_as_user(_command: &mut Command, _user: &str) -> std::io::Result<()> {
        Err(std::io::Error::new(
            std::io::ErrorKind::Unsupported,
            "the user option is not supported on this platform",
        ))
    }

    /// The CLI process alone, or with [`ProcessScope::Tree`] a Job Object
    /// holding the CLI and its descendants.
    ///
    /// With [`ProcessScope::Child`] only the CLI is terminated, as the
    /// Python SDK terminates only its child (`subprocess_cli.py:984-1001`),
    /// and nothing ends it when this process dies: Windows closes the pipe
    /// to its input then, the end of input the TypeScript SDK gives its
    /// child at exit (`e.stdin.end()`). The child is still killed on drop,
    /// so a runtime dropped with a session open ends the CLI.
    ///
    /// With [`ProcessScope::Tree`] the job is created with kill-on-close, so
    /// closing its handle, which happens when this value is dropped or when
    /// this process dies, ends every process still in it.
    #[derive(Debug)]
    pub(crate) struct ProcessTree {
        job: Option<OwnedHandle>,
    }

    impl ProcessTree {
        pub(crate) fn attach(child: &Child, scope: ProcessScope) -> Self {
            if scope != ProcessScope::Tree {
                return Self { job: None };
            }
            let job = child.raw_handle().and_then(|process| {
                create_job(process)
                    .inspect_err(|error| {
                        tracing::warn!(%error, "could not place Claude Code in a Job Object");
                    })
                    .ok()
            });
            Self { job }
        }

        pub(crate) fn terminate(&self, child: &mut Child) {
            self.terminate_job();
            let _ = child.start_kill();
        }

        pub(crate) fn kill(&self, child: &mut Child) {
            self.terminate(child);
        }

        /// Ends the processes left in the job, if any, once the child has
        /// exited. Windows has no signal a console-less process can handle,
        /// so they are terminated at once, whatever `grace` is.
        pub(crate) fn sweep(&mut self, _grace: std::time::Duration) {
            self.terminate_job();
            self.job = None;
        }

        fn terminate_job(&self) {
            if let Some(job) = &self.job {
                unsafe {
                    TerminateJobObject(job.as_raw_handle(), FORCED_EXIT_CODE);
                }
            }
        }
    }

    /// Creates a kill-on-close job and assigns `process` to it. The job
    /// handle returned by the system is wrapped at once in an `OwnedHandle`,
    /// which closes it on every path; `process` is a live handle borrowed
    /// from the `Child` for the duration of the call.
    fn create_job(process: RawHandle) -> std::io::Result<OwnedHandle> {
        let raw = unsafe { CreateJobObjectW(std::ptr::null(), std::ptr::null()) };
        if raw.is_null() {
            return Err(std::io::Error::last_os_error());
        }
        let job = unsafe { OwnedHandle::from_raw_handle(raw) };

        let mut limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
        limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        let size = u32::try_from(size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>())
            .map_err(std::io::Error::other)?;
        let configured = unsafe {
            SetInformationJobObject(
                job.as_raw_handle(),
                JobObjectExtendedLimitInformation,
                (&raw const limits).cast(),
                size,
            )
        };
        if configured == 0 {
            return Err(std::io::Error::last_os_error());
        }

        let assigned = unsafe { AssignProcessToJobObject(job.as_raw_handle(), process) };
        if assigned == 0 {
            return Err(std::io::Error::last_os_error());
        }
        Ok(job)
    }
}
