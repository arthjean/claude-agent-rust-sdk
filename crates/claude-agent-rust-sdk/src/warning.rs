//! Warnings that reach a program which set up no logging.
//!
//! The crate logs its warnings through `tracing`. Without a global default
//! subscriber `tracing` drops them, where the Python SDK still shows them:
//! `logging` falls back to its last-resort handler and `warnings.warn`
//! prints, both to standard error. So a warning is also written to the
//! standard error of the program when no global default subscriber is set.
//!
//! A subscriber set with `tracing::subscriber::with_default` does not
//! count: it does not reach the tasks a session spawns on other threads.
//! The check therefore reads the default dispatcher from a new thread,
//! which sees the global default only, rather than
//! `tracing::dispatcher::has_been_set`, which a scoped default sets too.

use std::io::Write;

use tracing::subscriber::NoSubscriber;

/// Writes `text` as one line on the standard error of the program when no
/// global default subscriber is set. A failed write, such as on a closed
/// standard error, is dropped.
pub(crate) fn print_without_subscriber(text: &str) {
    if global_subscriber_set() {
        return;
    }
    let mut stderr = std::io::stderr().lock();
    let _ = writeln!(stderr, "{text}");
}

/// Whether a global default subscriber is set, read on a thread of its
/// own, where no scoped default is current. When the thread cannot be
/// started, the answer is yes, so nothing is printed twice.
fn global_subscriber_set() -> bool {
    std::thread::scope(|scope| {
        std::thread::Builder::new()
            .spawn_scoped(scope, || {
                tracing::dispatcher::get_default(|dispatch| !dispatch.is::<NoSubscriber>())
            })
            .map_or(true, |reader| reader.join().unwrap_or(true))
    })
}
