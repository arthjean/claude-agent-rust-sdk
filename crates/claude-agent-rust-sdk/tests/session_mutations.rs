#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

mod common;

common::transcripts::shared_config_dir_before_main!();

use std::collections::HashSet;

use claude_agent_rust_sdk::ErrorKind;
use claude_agent_rust_sdk::{
    Error, ForkSessionOptions, ListSessionsOptions, SessionMessagesOptions, delete_session,
    fork_session, get_session_info, get_session_messages, list_sessions, rename_session,
    tag_session,
};
use serde_json::{Value, json};

use common::transcripts::{
    LongPair, Project, assistant, conversation, foreign_project_dir, new_id, read_lines,
    session_recording, user,
};

fn transcript(project: &Project, id: &str) -> Vec<Value> {
    let ids: Vec<String> = (0..4).map(|_| new_id()).collect();
    let lines = vec![
        user(&ids[0], None, id, Value::from("first prompt")),
        assistant(&ids[1], Some(&ids[0]), id, "answer"),
        json!({"type": "progress", "uuid": ids[2], "parentUuid": ids[1], "sessionId": id}),
        user(&ids[3], Some(&ids[2]), id, Value::from("second prompt")),
    ];
    project.write(id, &lines);
    lines
}

#[test]
fn rename_appends_a_trimmed_custom_title_and_the_last_wins() {
    let project = Project::new();
    let id = new_id();
    project.write(&id, &conversation(&id, "hello", json!({})));
    rename_session(&id, "  First  ", Some(project.path())).unwrap();
    rename_session(&id, "Second", Some(project.path())).unwrap();
    let text = std::fs::read_to_string(project.transcript(&id)).unwrap();
    let last = text.lines().last().unwrap();
    assert_eq!(
        serde_json::from_str::<Value>(last).unwrap(),
        json!({"type": "custom-title", "customTitle": "Second", "sessionId": id})
    );
    assert_eq!(
        last,
        format!(r#"{{"type":"custom-title","customTitle":"Second","sessionId":"{id}"}}"#),
        "the line is compact JSON with the keys in the CLI order"
    );
    assert!(text.contains(r#""customTitle":"First""#));
    assert_eq!(
        get_session_info(&id, Some(project.path())).unwrap().summary,
        "Second"
    );
}

#[test]
fn rename_rejects_bad_input_and_missing_sessions() {
    let project = Project::new();
    let id = new_id();
    project.write(&id, &conversation(&id, "hello", json!({})));
    assert_eq!(
        rename_session("bad", "t", None)
            .as_ref()
            .err()
            .map(Error::kind),
        Some(ErrorKind::Config)
    );
    for title in ["", "   ", "\n\t"] {
        let error = rename_session(&id, title, Some(project.path())).unwrap_err();
        assert_eq!(error.kind(), ErrorKind::Config, "{title:?}");
        assert!(
            error.to_string().contains("title must be non-empty"),
            "{title:?}: {error}"
        );
    }
    assert_eq!(
        rename_session(&new_id(), "t", Some(project.path()))
            .as_ref()
            .err()
            .map(Error::kind),
        Some(ErrorKind::SessionNotFound)
    );
}

#[test]
fn tagging_rejects_a_blank_tag_and_a_missing_session() {
    let project = Project::new();
    let id = new_id();
    project.write(&id, &conversation(&id, "hello", json!({})));
    for tag in ["", "   "] {
        let error = tag_session(&id, Some(tag), Some(project.path())).unwrap_err();
        assert_eq!(error.kind(), ErrorKind::Config, "{tag:?}");
        assert!(
            error.to_string().contains("tag must be non-empty"),
            "{tag:?}: {error}"
        );
    }
    assert_eq!(
        tag_session(&new_id(), Some("tag"), Some(project.path()))
            .as_ref()
            .err()
            .map(Error::kind),
        Some(ErrorKind::SessionNotFound)
    );
}

#[test]
fn empty_transcripts_are_not_touched_and_count_as_missing() {
    let project = Project::new();
    let id = new_id();
    std::fs::write(project.transcript(&id), "").unwrap();
    assert_eq!(
        rename_session(&id, "t", Some(project.path()))
            .as_ref()
            .err()
            .map(Error::kind),
        Some(ErrorKind::SessionNotFound)
    );
    assert_eq!(
        tag_session(&id, Some("x"), Some(project.path()))
            .as_ref()
            .err()
            .map(Error::kind),
        Some(ErrorKind::SessionNotFound)
    );
    assert_eq!(std::fs::metadata(project.transcript(&id)).unwrap().len(), 0);
}

#[test]
fn appends_never_create_the_file() {
    let project = Project::new();
    let id = new_id();
    assert!(rename_session(&id, "t", Some(project.path())).is_err());
    assert!(!project.transcript(&id).exists());
}

#[test]
fn a_transcript_whose_parent_directory_is_missing_counts_as_session_not_found() {
    let project = Project::new();
    let id = new_id();
    std::fs::remove_dir(&project.dir).unwrap();
    assert!(!project.transcript(&id).parent().unwrap().exists());
    assert_eq!(
        rename_session(&id, "t", Some(project.path()))
            .as_ref()
            .err()
            .map(Error::kind),
        Some(ErrorKind::SessionNotFound)
    );
    assert_eq!(
        tag_session(&id, Some("x"), Some(project.path()))
            .as_ref()
            .err()
            .map(Error::kind),
        Some(ErrorKind::SessionNotFound)
    );
    assert!(!project.dir.exists());

    #[cfg(unix)]
    {
        let project = Project::new();
        let elsewhere = tempfile::tempdir().unwrap();
        let regular_file = elsewhere.path().join("regular-file");
        std::fs::write(&regular_file, "x").unwrap();
        for target in [
            elsewhere.path().join("missing").join("transcript.jsonl"),
            regular_file.join("transcript.jsonl"),
        ] {
            let id = new_id();
            std::os::unix::fs::symlink(&target, project.transcript(&id)).unwrap();
            assert!(
                rename_session(&id, "t", Some(project.path()))
                    .as_ref()
                    .err()
                    .map(Error::kind)
                    == Some(ErrorKind::SessionNotFound),
                "{}",
                target.display()
            );
            assert!(!target.exists());
        }
    }
}

const NO_PROJECTS_HOST_VARIABLE: &str = "CLAUDE_AGENT_RUST_SDK_TEST_NO_PROJECTS_HOST";

#[test]
fn host_process_for_the_missing_projects_directory_test() {
    if std::env::var_os(NO_PROJECTS_HOST_VARIABLE).is_none() {
        return;
    }
    let outcome = match rename_session(&new_id(), "title", None) {
        Err(error) if error.kind() == ErrorKind::SessionNotFound => {
            format!("session-not-found: {error}")
        }
        other => format!("{other:?}"),
    };
    println!("rename-outcome={outcome}");
}

#[test]
fn rename_without_a_projects_directory_reports_the_session_as_not_found() {
    let root = tempfile::tempdir().unwrap();
    let config_dir = root.path().join("nonexistent");
    let output = std::process::Command::new(std::env::current_exe().unwrap())
        .args([
            "host_process_for_the_missing_projects_directory_test",
            "--exact",
            "--nocapture",
            "--test-threads=1",
        ])
        .env(NO_PROJECTS_HOST_VARIABLE, "1")
        .env(common::transcripts::KEEP_CONFIG_DIR_VARIABLE, "1")
        .env("CLAUDE_CONFIG_DIR", &config_dir)
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.contains("rename-outcome=session-not-found"),
        "{stdout}"
    );
    assert!(stdout.contains("(no projects directory)"), "{stdout}");
    assert!(!config_dir.exists());
}

#[test]
fn rename_without_a_directory_skips_empty_stubs() {
    let first = Project::new();
    let second = Project::new();
    for (stub, real) in [(&first, &second), (&second, &first)] {
        let id = new_id();
        std::fs::write(stub.transcript(&id), "").unwrap();
        real.write(&id, &conversation(&id, "hello", json!({})));
        rename_session(&id, "Found", None).unwrap();
        assert_eq!(
            get_session_info(&id, Some(real.path())).unwrap().summary,
            "Found"
        );
        assert_eq!(std::fs::metadata(stub.transcript(&id)).unwrap().len(), 0);
    }
}

#[test]
fn a_tag_is_appended_as_compact_json_in_the_field_order_of_the_cli() {
    let project = Project::new();
    let id = new_id();
    project.write(&id, &conversation(&id, "hello", json!({})));

    tag_session(&id, Some("mytag"), Some(project.path())).unwrap();

    let text = std::fs::read_to_string(project.transcript(&id)).unwrap();
    assert_eq!(
        text.trim_end().lines().last(),
        Some(format!(r#"{{"type":"tag","tag":"mytag","sessionId":"{id}"}}"#).as_str())
    );
}

#[test]
fn tags_are_sanitized_cleared_with_none_and_the_last_wins() {
    let project = Project::new();
    let id = new_id();
    project.write(&id, &conversation(&id, "hello", json!({})));
    tag_session(
        &id,
        Some("  exp\u{200b}eri\u{202e}ment\u{feff} "),
        Some(project.path()),
    )
    .unwrap();
    assert_eq!(
        get_session_info(&id, Some(project.path()))
            .unwrap()
            .tag
            .as_deref(),
        Some("experiment")
    );
    let last = read_lines(&project.transcript(&id)).pop().unwrap();
    assert_eq!(
        last,
        json!({"type": "tag", "tag": "experiment", "sessionId": id})
    );

    tag_session(&id, Some("\u{ff21}"), Some(project.path())).unwrap();
    assert_eq!(
        get_session_info(&id, Some(project.path()))
            .unwrap()
            .tag
            .as_deref(),
        Some("A")
    );
    tag_session(&id, None, Some(project.path())).unwrap();
    assert_eq!(
        read_lines(&project.transcript(&id)).pop().unwrap()["tag"],
        ""
    );
    assert_eq!(
        get_session_info(&id, Some(project.path())).unwrap().tag,
        None
    );

    assert_eq!(
        tag_session(&id, Some("\u{200b}\u{200d}  "), Some(project.path()))
            .as_ref()
            .err()
            .map(Error::kind),
        Some(ErrorKind::Config)
    );
    assert_eq!(
        tag_session("bad", Some("x"), None)
            .as_ref()
            .err()
            .map(Error::kind),
        Some(ErrorKind::Config)
    );
}

#[test]
fn concurrent_rename_and_tag_both_land() {
    let project = Project::new();
    let id = new_id();
    project.write(&id, &conversation(&id, "hello", json!({})));
    let path = project.path().to_path_buf();
    let threads: Vec<_> = (0..8)
        .map(|index| {
            let id = id.clone();
            let path = path.clone();
            std::thread::spawn(move || {
                if index % 2 == 0 {
                    rename_session(&id, &format!("title {index}"), Some(&path)).unwrap();
                } else {
                    tag_session(&id, Some(&format!("tag{index}")), Some(&path)).unwrap();
                }
            })
        })
        .collect();
    for thread in threads {
        thread.join().unwrap();
    }
    let lines = read_lines(&project.transcript(&id));
    assert_eq!(lines.len(), 2 + 8);
    assert_eq!(
        lines
            .iter()
            .filter(|line| line["type"] == "custom-title")
            .count(),
        4
    );
    assert_eq!(lines.iter().filter(|line| line["type"] == "tag").count(), 4);
}

#[test]
fn delete_removes_the_transcript_and_the_subagent_directory() {
    let project = Project::new();
    let id = new_id();
    project.write(&id, &conversation(&id, "hello", json!({})));
    let subagents = project.dir.join(&id).join("subagents");
    std::fs::create_dir_all(&subagents).unwrap();
    std::fs::write(subagents.join("agent-a.jsonl"), "{}\n").unwrap();
    delete_session(&id, Some(project.path())).unwrap();
    assert!(!project.transcript(&id).exists());
    assert!(!project.dir.join(&id).exists());
    assert!(
        list_sessions(
            ListSessionsOptions::new()
                .directory(project.path())
                .include_worktrees(false)
        )
        .is_empty()
    );
    assert_eq!(
        delete_session(&id, Some(project.path()))
            .as_ref()
            .err()
            .map(Error::kind),
        Some(ErrorKind::SessionNotFound)
    );
    assert_eq!(
        delete_session("bad", None).as_ref().err().map(Error::kind),
        Some(ErrorKind::Config)
    );

    let other = new_id();
    project.write(&other, &conversation(&other, "hello", json!({})));
    delete_session(&other, None).unwrap();
    assert!(!project.transcript(&other).exists());
}

#[test]
fn fork_writes_a_relinked_copy_with_new_ids() {
    let project = Project::new();
    let id = new_id();
    let mut source = transcript(&project, &id);
    source[0]["slug"] = Value::from("leak");
    source[0]["teamName"] = Value::from("team");
    source[0]["agentName"] = Value::from("agent");
    let mut side = user(&new_id(), None, &id, Value::from("side"));
    side["isSidechain"] = Value::Bool(true);
    source.push(side);
    source
        .push(json!({"type": "content-replacement", "sessionId": id, "replacements": [{"x": 1}]}));
    source.push(
        json!({"type": "content-replacement", "sessionId": "other", "replacements": [{"y": 2}]}),
    );
    project.write(&id, &source);

    let fork = fork_session(&id, ForkSessionOptions::new().directory(project.path())).unwrap();
    assert_ne!(fork.session_id, id);
    let path = project.transcript(&fork.session_id);
    let lines = read_lines(&path);
    assert_eq!(lines.len(), 3 + 2);
    let originals: HashSet<String> = source
        .iter()
        .filter_map(|line| line["uuid"].as_str().map(str::to_owned))
        .collect();
    for line in &lines[..3] {
        assert!(!originals.contains(line["uuid"].as_str().unwrap()));
        assert_eq!(line["sessionId"], fork.session_id.as_str());
        assert_eq!(line["isSidechain"], false);
        assert_eq!(line["forkedFrom"]["sessionId"], id.as_str());
        for stale in ["slug", "teamName", "agentName"] {
            assert!(line.get(stale).is_none(), "{stale} is kept: {line}");
        }
    }
    assert!(
        lines
            .iter()
            .all(|line| line["sessionId"] == fork.session_id.as_str()),
        "every line of the fork carries its session id: {lines:#?}"
    );
    assert_eq!(lines[1]["parentUuid"], lines[0]["uuid"]);
    assert_eq!(
        lines[2]["parentUuid"], lines[1]["uuid"],
        "relinked across the dropped progress entry"
    );
    assert_eq!(lines[0]["forkedFrom"]["messageUuid"], source[0]["uuid"]);
    assert_eq!(lines[3]["type"], "content-replacement");
    assert_eq!(lines[3]["replacements"], json!([{"x": 1}]));
    assert_eq!(lines[4]["type"], "custom-title");
    assert_eq!(lines[4]["customTitle"], "first prompt (fork)");
    assert_eq!(
        get_session_info(&fork.session_id, Some(project.path()))
            .unwrap()
            .summary,
        "first prompt (fork)"
    );
    assert_eq!(
        get_session_messages(
            &fork.session_id,
            SessionMessagesOptions::new().directory(project.path())
        )
        .len(),
        3
    );

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(
            std::fs::metadata(&path).unwrap().permissions().mode() & 0o777,
            0o600
        );
    }
}

#[cfg(feature = "preserve-order")]
#[test]
fn fork_keeps_the_key_order_of_each_entry_as_upstream_does() {
    let project = Project::new();
    let id = new_id();
    let first = new_id();
    let entry = json!({
        "parentUuid": null,
        "isSidechain": false,
        "userType": "external",
        "cwd": "/work",
        "sessionId": id,
        "version": "2.1.329",
        "gitBranch": "main",
        "type": "user",
        "message": {"role": "user", "content": "hello"},
        "uuid": first,
        "timestamp": "2026-11-20T10:00:00.000Z",
        "slug": "leak",
    });
    let source = project.transcript(&id);
    std::fs::create_dir_all(source.parent().unwrap()).unwrap();
    std::fs::write(&source, format!("{entry}\n")).unwrap();

    let fork = fork_session(&id, ForkSessionOptions::new().directory(project.path())).unwrap();
    let text = std::fs::read_to_string(project.transcript(&fork.session_id)).unwrap();
    let first_line = text.lines().next().unwrap();
    let keys: Vec<String> = serde_json::from_str::<serde_json::Map<String, Value>>(first_line)
        .unwrap()
        .keys()
        .cloned()
        .collect();
    assert_eq!(
        keys,
        [
            "parentUuid",
            "isSidechain",
            "userType",
            "cwd",
            "sessionId",
            "version",
            "gitBranch",
            "type",
            "message",
            "uuid",
            "timestamp",
            "logicalParentUuid",
            "forkedFrom",
        ],
        "the original keys keep their place, the new ones follow in upstream order: {first_line}"
    );
}

#[test]
fn a_tag_keeps_a_character_assigned_after_unicode_15() {
    let project = Project::new();
    let id = new_id();
    project.write(&id, &conversation(&id, "hello", json!({})));
    tag_session(&id, Some("a\u{10d40}b\u{e000}"), Some(project.path())).unwrap();
    assert_eq!(
        get_session_info(&id, Some(project.path()))
            .unwrap()
            .tag
            .as_deref(),
        Some("a\u{10d40}b"),
        "Garay (Unicode 16) is assigned, the private-use character is removed"
    );
}

#[test]
fn fork_splits_lines_on_newlines_only_and_keeps_an_entry_holding_a_line_separator() {
    let project = Project::new();
    let id = new_id();
    let mut source = transcript(&project, &id);
    source[3]["message"]["content"] = Value::from("before\u{2028}after\u{85}end");
    project.write(&id, &source);
    let raw = std::fs::read_to_string(project.transcript(&id)).unwrap();
    assert!(raw.contains('\u{2028}'), "the separator is written raw");

    let fork = fork_session(&id, ForkSessionOptions::new().directory(project.path())).unwrap();
    let messages = get_session_messages(
        &fork.session_id,
        SessionMessagesOptions::new().directory(project.path()),
    );
    assert_eq!(messages.len(), 3);
    assert_eq!(
        messages[2].message["content"],
        "before\u{2028}after\u{85}end"
    );
}

#[test]
fn fork_cuts_inclusively_and_honors_titles() {
    let project = Project::new();
    let id = new_id();
    let source = transcript(&project, &id);
    rename_session(&id, "Original", Some(project.path())).unwrap();
    let cut = source[1]["uuid"].as_str().unwrap();
    let fork = fork_session(
        &id,
        ForkSessionOptions::new()
            .directory(project.path())
            .up_to_message_id(cut)
            .title(" Branch "),
    )
    .unwrap();
    let lines = read_lines(&project.transcript(&fork.session_id));
    assert_eq!(lines.len(), 3);
    assert_eq!(lines[1]["forkedFrom"]["messageUuid"], cut);
    assert_eq!(lines[2]["customTitle"], "Branch");

    let derived = fork_session(&id, ForkSessionOptions::new()).unwrap();
    let lines = read_lines(&project.transcript(&derived.session_id));
    assert_eq!(lines.last().unwrap()["customTitle"], "Original (fork)");
}

#[test]
fn fork_errors_create_no_file() {
    let project = Project::new();
    let id = new_id();
    transcript(&project, &id);
    let before = std::fs::read_dir(&project.dir).unwrap().count();
    assert_eq!(
        fork_session(
            &id,
            ForkSessionOptions::new()
                .directory(project.path())
                .up_to_message_id(new_id())
        )
        .as_ref()
        .err()
        .map(Error::kind),
        Some(ErrorKind::Config)
    );
    assert_eq!(
        fork_session(
            &id,
            ForkSessionOptions::new()
                .directory(project.path())
                .up_to_message_id("bad")
        )
        .as_ref()
        .err()
        .map(Error::kind),
        Some(ErrorKind::Config)
    );
    assert_eq!(
        fork_session(
            &new_id(),
            ForkSessionOptions::new().directory(project.path())
        )
        .as_ref()
        .err()
        .map(Error::kind),
        Some(ErrorKind::SessionNotFound)
    );
    assert_eq!(
        fork_session("bad", ForkSessionOptions::new())
            .as_ref()
            .err()
            .map(Error::kind),
        Some(ErrorKind::Config)
    );
    let only_meta = new_id();
    project.write(
        &only_meta,
        &[json!({"type": "custom-title", "customTitle": "t"})],
    );
    assert_eq!(
        fork_session(
            &only_meta,
            ForkSessionOptions::new().directory(project.path())
        )
        .as_ref()
        .err()
        .map(Error::kind),
        Some(ErrorKind::Config)
    );
    assert_eq!(std::fs::read_dir(&project.dir).unwrap().count(), before + 1);
}

#[test]
fn fork_ends_on_a_cycle_of_progress_parents() {
    let project = Project::new();
    let id = new_id();
    let lines = vec![
        json!({"type": "progress", "uuid": "p1", "parentUuid": "p2", "sessionId": id}),
        json!({"type": "progress", "uuid": "p2", "parentUuid": "p1", "sessionId": id}),
        user("u1", Some("p1"), &id, Value::from("prompt")),
        assistant("a1", Some("u1"), &id, "answer"),
    ];
    project.write(&id, &lines);
    let directory = project.path().to_path_buf();
    let (sender, receiver) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let forked = fork_session(&id, ForkSessionOptions::new().directory(&directory));
        sender.send(forked.map(|fork| fork.session_id)).unwrap();
    });
    let fork = receiver
        .recv_timeout(std::time::Duration::from_secs(20))
        .expect("the fork loops on the cycle")
        .unwrap();
    let messages = get_session_messages(
        &fork,
        SessionMessagesOptions::new().directory(project.path()),
    );
    assert_eq!(messages.len(), 2);
    assert_eq!(messages[0].message["content"], "prompt");
    let forked_user = std::fs::read_to_string(project.transcript(&fork))
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str::<Value>(line).unwrap())
        .find(|entry| entry["type"] == "user")
        .unwrap();
    assert_eq!(
        forked_user["parentUuid"],
        Value::Null,
        "the forked message gets no parent"
    );
}

#[test]
fn titles_and_tags_are_stripped_of_what_python_strip_removes() {
    let project = Project::new();
    let id = new_id();
    project.write(&id, &conversation(&id, "hello", json!({})));
    let blank = rename_session(&id, "\u{1f}\u{1c}", Some(project.path())).unwrap_err();
    assert_eq!(blank.kind(), ErrorKind::Config);
    rename_session(&id, "\u{1d} Title \u{3000}", Some(project.path())).unwrap();
    tag_session(&id, Some("\u{1c}tag\u{1e}"), Some(project.path())).unwrap();
    let info = get_session_info(&id, Some(project.path())).unwrap();
    assert_eq!(info.custom_title.as_deref(), Some("Title"));
    assert_eq!(info.tag.as_deref(), Some("tag"));
}

#[test]
fn titles_tags_and_forks_are_written_with_raw_utf8_as_the_cli_writes() {
    let project = Project::new();
    let id = new_id();
    let mut source = transcript(&project, &id);
    source[3]["message"]["content"] = Value::from("caf\u{e9} \u{1f600}");
    project.write(&id, &source);
    rename_session(&id, "Caf\u{e9}", Some(project.path())).unwrap();
    tag_session(&id, Some("\u{e9}t\u{e9}"), Some(project.path())).unwrap();
    let text = std::fs::read_to_string(project.transcript(&id)).unwrap();
    assert!(text.contains(r#""customTitle":"Café""#), "{text}");
    assert!(text.contains(r#""tag":"été""#), "{text}");
    assert!(!text.contains("\\u00e9"), "{text}");

    let fork = fork_session(&id, ForkSessionOptions::new().directory(project.path())).unwrap();
    let forked = std::fs::read_to_string(project.transcript(&fork.session_id)).unwrap();
    assert!(forked.contains("caf\u{e9} \u{1f600}"), "{forked}");
    assert!(!forked.contains("\\u"), "{forked}");
}

/// Alpha's session, stored under a hash this crate does not compute, and the
/// bytes of its transcript.
fn alpha_session(pair: &LongPair) -> (String, std::path::PathBuf, Vec<u8>) {
    let alpha_dir = foreign_project_dir(&pair.alpha, "bunaaa");
    let id = session_recording(&alpha_dir, &pair.alpha, "alpha");
    let transcript = alpha_dir.join(format!("{id}.jsonl"));
    std::fs::create_dir_all(alpha_dir.join(&id).join("subagents")).unwrap();
    let bytes = std::fs::read(&transcript).unwrap();
    (id, transcript, bytes)
}

#[test]
fn deleting_from_a_long_project_never_resolves_a_project_sharing_its_prefix() {
    let pair = LongPair::new();
    let (alpha_id, transcript, _) = alpha_session(&pair);
    for with_beta_session in [false, true] {
        if with_beta_session {
            session_recording(
                &foreign_project_dir(&pair.beta, "bunbbb"),
                &pair.beta,
                "beta",
            );
        }
        let error = delete_session(&alpha_id, Some(&pair.beta)).unwrap_err();
        assert_eq!(error.kind(), ErrorKind::SessionNotFound);
        assert!(transcript.is_file());
        assert!(transcript.with_extension("").is_dir());
    }
}

#[test]
fn renaming_or_tagging_from_a_long_project_leaves_a_project_sharing_its_prefix_unchanged() {
    let pair = LongPair::new();
    let (alpha_id, transcript, bytes) = alpha_session(&pair);
    for with_beta_session in [false, true] {
        if with_beta_session {
            session_recording(
                &foreign_project_dir(&pair.beta, "bunbbb"),
                &pair.beta,
                "beta",
            );
        }
        assert_eq!(
            rename_session(&alpha_id, "stolen", Some(&pair.beta))
                .unwrap_err()
                .kind(),
            ErrorKind::SessionNotFound
        );
        assert_eq!(
            tag_session(&alpha_id, Some("stolen"), Some(&pair.beta))
                .unwrap_err()
                .kind(),
            ErrorKind::SessionNotFound
        );
        assert_eq!(std::fs::read(&transcript).unwrap(), bytes);
    }
}

#[test]
fn forking_from_a_long_project_never_copies_a_session_of_a_project_sharing_its_prefix() {
    let pair = LongPair::new();
    let (alpha_id, transcript, bytes) = alpha_session(&pair);
    let alpha_dir = transcript.parent().unwrap().to_path_buf();
    let files = || std::fs::read_dir(&alpha_dir).unwrap().count();
    let before = files();
    let error = fork_session(&alpha_id, ForkSessionOptions::new().directory(&pair.beta))
        .map(|_| ())
        .unwrap_err();
    assert_eq!(error.kind(), ErrorKind::SessionNotFound);
    assert_eq!(files(), before);
    assert_eq!(std::fs::read(&transcript).unwrap(), bytes);
    fork_session(&alpha_id, ForkSessionOptions::new().directory(&pair.alpha)).unwrap();
    assert_eq!(files(), before + 1);
}

#[test]
fn a_long_project_deletes_its_own_session_stored_under_another_hash() {
    let pair = LongPair::new();
    let beta_dir = foreign_project_dir(&pair.beta, "bunbbb");
    let beta_id = session_recording(&beta_dir, &pair.beta, "beta");
    let (_, alpha_transcript, _) = alpha_session(&pair);
    delete_session(&beta_id, Some(&pair.beta)).unwrap();
    assert!(!beta_dir.join(format!("{beta_id}.jsonl")).exists());
    assert!(alpha_transcript.is_file());
}
