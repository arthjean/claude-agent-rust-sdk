#![cfg(feature = "testing")]
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

//! A redaction that passes the backtrack limit quotes nothing: the process
//! error falls back to its text without the error output, which
//! `Error::stderr` still holds. The limit is set for the whole process, so
//! this file is a test binary of its own.

use claude_agent_rust_sdk::testing::{redact_stderr, set_redaction_backtrack_limit};
use claude_agent_rust_sdk::{Error, ErrorKind};

#[test]
fn a_redaction_past_the_backtrack_limit_leaves_the_error_output_out_of_the_text() {
    let written = format!("Authorization: Bearer {}", "a1".repeat(40));
    set_redaction_backtrack_limit(Some(1));
    let fallback = redact_stderr(&written).is_none();
    let error = Error::process(
        "Command failed with exit code 1",
        Some(1),
        Some(written.clone()),
    );
    set_redaction_backtrack_limit(None);

    assert!(fallback, "the lowered limit takes the fallback path");
    assert_eq!(error.kind(), ErrorKind::Process);
    assert_eq!(
        error.to_string(),
        "Command failed with exit code 1 (exit code: 1)"
    );
    assert!(!error.to_string().contains(". stderr:"));
    assert_eq!(error.stderr(), Some(written.as_str()));
    assert!(
        redact_stderr(&written).is_some(),
        "the default limit is restored"
    );
}
