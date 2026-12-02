//! Session transcripts: listing, reading, editing, storing, and resuming.
//!
//! The CLI writes one JSONL transcript per session under
//! `<config>/projects/<project>/<session id>.jsonl`, where `<config>` is
//! `CLAUDE_CONFIG_DIR` or `~/.claude` and `<project>` is the sanitized
//! working directory (see [`project_key_for_directory`]). A
//! `CLAUDE_CONFIG_DIR` that is not UTF-8 is used byte for byte; with
//! neither the variable nor a home directory, nothing is found.
//!
//! The functions reading or changing the local disk are synchronous, like
//! the upstream Python SDK, and block on filesystem calls: from async code,
//! run them inside `tokio::task::spawn_blocking`. Their counterparts
//! working against a [`SessionStore`](crate::SessionStore) are async.
//!
//! Reading and importing transcripts differ from upstream in deliberate
//! ways:
//!
//! - A transcript that is not valid UTF-8 is read with each invalid
//!   sequence replaced by U+FFFD, on disk, on import, and for the
//!   credentials of a resume; Python decodes strictly and raises
//!   `UnicodeDecodeError`.
//! - A line is read as the CLI output is: a lone surrogate escape
//!   (`\ud83d`) becomes U+FFFD, where Python keeps the surrogate, and in
//!   a line nested more than 512 levels deep each array or object at that
//!   depth is kept as its JSON text, a string, which a fork or an import
//!   writes in place of the nested value; Python reads any depth its
//!   interpreter allows.
//! - A fork cuts the transcript on `\n` only. Python's `splitlines` also
//!   cuts on U+2028, U+2029, and U+0085, which a JSON string may hold
//!   unescaped, and loses the entry.
//! - An import skips a line that is valid JSON but not an object, where
//!   Python hands it to the store, and leaves out a subagent file named
//!   only `.jsonl`, which Python imports under the subpath `subagents/`.
//! - Reading a subagent from a store without `list_subkeys` returns
//!   nothing for an agent id that is not one path segment (one holding
//!   `/`, `\`, or NUL); Python refuses only the empty id and
//!   lets the id reach the subpath the store loads.
//! - The 1 MiB batch limit of an import counts the UTF-8 bytes of each
//!   line, where Python counts its characters.
//! - The lines rename, tag, and fork write hold raw UTF-8, as the CLI
//!   writes its transcripts; Python escapes every character outside ASCII.
//! - A session read from a store is serialized compact with raw UTF-8, as
//!   the CLI writes it, so its `file_size` and the 64 KiB windows its
//!   metadata is read from are those of the local file; Python escapes
//!   every character outside ASCII.
//! - Tag sanitization uses the Unicode tables of the dependencies
//!   (Unicode 18), where Python uses those of its interpreter (15.1 on
//!   Python 3.13): a character assigned since Unicode 15 is kept.
//! - A project path whose sanitized name is over 200 units resolves to
//!   its exact directory and every other directory named by the 200-unit
//!   prefix whose transcripts record the path, as the CLI resolves it;
//!   Python takes the first prefix match unchecked, so two long paths
//!   sharing the prefix read, rename, tag, and delete each other's
//!   sessions. Listing (worktrees included), reading, and every mutation
//!   go through this one lookup. The reading rule is that of upstream's
//!   unmerged `fix/long-path-session-dirs` branch.
//! - A subagent turn that ran tools in parallel is read whole, every call
//!   and result, as a main transcript is; Python's plain walk keeps one
//!   branch of the fork. This is upstream's unmerged
//!   `fix/subagent-parallel-tool-reads` branch.

mod chain;
mod disk;
mod jsonl;
mod lite;
mod mutations;
mod options;
mod paths;
mod store;
mod summary;
mod timestamp;

use serde::{Deserialize, Serialize};
use serde_json::Value;

pub(crate) use chain::split_agent_metadata;
pub(crate) use disk::agent_metadata_sidecar_path;
pub use disk::{
    get_session_info, get_session_messages, get_subagent_messages, list_sessions, list_subagents,
};
pub(crate) use jsonl::plain_line;
pub(crate) use lite::python_strip;
pub use mutations::{
    ForkSessionResult, delete_session, delete_session_via_store, fork_session,
    fork_session_via_store, rename_session, rename_session_via_store, tag_session,
    tag_session_via_store,
};
pub use options::{
    ForkSessionOptions, ImportSessionOptions, ListSessionsOptions, SessionMessagesOptions,
};
pub use paths::project_key_for_directory;
#[cfg(target_os = "macos")]
pub(crate) use paths::run_with_limit;
pub(crate) use paths::{canonicalize_path, projects_dir};
pub(crate) use store::{MAX_PENDING_BYTES, MAX_PENDING_ENTRIES};
pub use store::{
    get_session_info_from_store, get_session_messages_from_store, get_subagent_messages_from_store,
    import_session_to_store, list_sessions_from_store, list_subagents_from_store,
};
pub use summary::fold_session_summary;
pub(crate) use timestamp::now_millis;

/// Metadata of a session, returned by [`list_sessions`] and
/// [`get_session_info`].
///
/// It holds only what the first and last 64 KiB of the transcript and its
/// file metadata reveal.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SdkSessionInfo {
    /// Id of the session, a UUID.
    pub session_id: String,
    /// Display title: the custom title, the last prompt, the summary, or
    /// the first prompt, in that order of preference.
    pub summary: String,
    /// Last modification time, in milliseconds since the Unix epoch.
    pub last_modified: i64,
    /// Size of the transcript in bytes. Set for local transcripts; may be
    /// `None` for a store.
    pub file_size: Option<u64>,
    /// Title set by the user, or generated by the model.
    pub custom_title: Option<String>,
    /// First meaningful prompt of the user.
    pub first_prompt: Option<String>,
    /// Git branch at the end of the session.
    pub git_branch: Option<String>,
    /// Working directory of the session.
    pub cwd: Option<String>,
    /// Tag set by the user.
    pub tag: Option<String>,
    /// Creation time in milliseconds since the Unix epoch, read from the
    /// first timestamp of the transcript.
    pub created_at: Option<i64>,
}

impl SdkSessionInfo {
    /// Creates the metadata of a session with only the required fields.
    #[must_use]
    pub fn new(
        session_id: impl Into<String>,
        summary: impl Into<String>,
        last_modified: i64,
    ) -> Self {
        Self {
            session_id: session_id.into(),
            summary: summary.into(),
            last_modified,
            file_size: None,
            custom_title: None,
            first_prompt: None,
            git_branch: None,
            cwd: None,
            tag: None,
            created_at: None,
        }
    }
}

/// Author of a [`SessionMessage`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
#[non_exhaustive]
pub enum SessionMessageType {
    /// A message of the user, tool results included.
    User,
    /// A message of the model.
    Assistant,
}

/// A user or assistant message read from a transcript, returned by
/// [`get_session_messages`] and [`get_subagent_messages`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SessionMessage {
    /// Author of the message.
    #[serde(rename = "type")]
    pub r#type: SessionMessageType,
    /// Id of the message.
    pub uuid: String,
    /// Id of the session the message belongs to.
    pub session_id: String,
    /// The raw API message: role, content, and the rest.
    pub message: Value,
    /// For a subagent message, the id of the `Agent` tool call that spawned
    /// the subagent, when its metadata is available. Always `None` for the
    /// messages of a main transcript.
    pub parent_tool_use_id: Option<String>,
    /// For a subagent spawned by another subagent, the id of that parent
    /// subagent. Always `None` for the messages of a main transcript.
    pub parent_agent_id: Option<String>,
}

/// Returns the id when it is a UUID, in any case.
pub(crate) fn validate_uuid(candidate: &str) -> Option<&str> {
    let bytes = candidate.as_bytes();
    let well_formed = bytes.len() == 36
        && bytes.iter().enumerate().all(|(index, byte)| match index {
            8 | 13 | 18 | 23 => *byte == b'-',
            _ => byte.is_ascii_hexdigit(),
        });
    well_formed.then_some(candidate)
}

impl SessionMessage {
    /// Creates a message of a stored transcript, with no parent.
    #[must_use]
    pub fn new(
        r#type: SessionMessageType,
        uuid: impl Into<String>,
        session_id: impl Into<String>,
        message: Value,
    ) -> Self {
        Self {
            r#type,
            uuid: uuid.into(),
            session_id: session_id.into(),
            message,
            parent_tool_use_id: None,
            parent_agent_id: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uuids_are_validated_in_any_case() {
        assert!(validate_uuid("550e8400-e29b-41d4-a716-446655440000").is_some());
        assert!(validate_uuid("550E8400-E29B-41D4-A716-446655440000").is_some());
        for invalid in [
            "",
            "not-a-uuid",
            "550e8400e29b41d4a716446655440000",
            "550e8400-e29b-41d4-a716-44665544000g",
        ] {
            assert!(validate_uuid(invalid).is_none(), "{invalid}");
        }
    }

    /// Python matches with `re.match` and a `$` anchor, which also matches
    /// before a final newline; the CLI never writes such an identifier.
    #[test]
    fn a_session_id_followed_by_a_newline_is_refused() {
        assert!(validate_uuid("550e8400-e29b-41d4-a716-446655440000\n").is_none());
        assert!(validate_uuid("550e8400-e29b-41d4-a716-446655440000\r\n").is_none());
    }
}
