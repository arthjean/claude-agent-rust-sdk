//! Comparison of what the application observed through each SDK.
//!
//! Each driver writes a journal when `PARITY_JOURNAL` names a file: one
//! JSON object per line, an event whose `event` key names its kind. The
//! format is documented in `parity/README.md`:
//!
//! - `message`: a message the application received, in `message`;
//! - `call`: a client method returned, with `step` (its index, `null` for
//!   the one-shot query), `method`, and `result` or `error`;
//! - `can_use_tool`, `hook`, `tool`: a callback ran, with its arguments;
//! - `stderr`: the stderr callback received `line`;
//! - `store_append`: the SDK appended `entries` under `key` to the session
//!   store.
//!
//! Events are grouped by kind, and kinds are not ordered against each
//! other, because a callback runs concurrently with the reading of
//! messages. Messages are paired the way stdin frames are: each gets a
//! label, its `$type`, then `:<subtype>` when it has one, then `#2`, `#3`
//! for a label seen again; messages are paired by label and compared, and
//! the order of the labels both sides share is compared too. So a message
//! one SDK drops and the other keeps is one difference, not a shift of
//! every message after it. Events of the other kinds are compared in the
//! order they were written, the first of one side with the first of the
//! other.
//!
//! Before comparison, each event is normalized by [`normalize`], whose
//! rules `parity/README.md` lists with their reasons. A difference has the
//! location `journal message <label>` or `journal <kind>[<index>]`,
//! followed by a JSON pointer into the event, or `journal messages` for
//! the order of the messages.
//!
//! The TypeScript SDK hands the application the CLI's JSON instead of
//! typed objects, so its driver journals a raw message (no `$type`), the
//! raw return value of a call, and the raw options of the permission
//! callback. [`compare_raw`] compares such a journal with a canonical one:
//! a raw message is labeled with the Python class the Python parser maps
//! it to (a type that parser does not know becomes `Unknown`, holding the
//! message as `data`, the form of the Rust driver), and a raw value is
//! compared by presence: each leaf of the canonical value must be held by
//! the raw one ([`presence`]).

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{Map, Value};

use super::compare::{Difference, Normalizer, diff_values, same, with_pointer};

/// Keys of the init frame that only `fake-claude` writes: the arguments
/// and variables it received, which the recording compares, and its
/// process id, which changes with every run.
const FAKE_INIT_KEYS: [&str; 4] = ["fake_args", "fake_env", "fake_pid", "fake_console_window"];

/// The events one driver wrote.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Journal {
    /// Events, in the order they were written.
    pub events: Vec<Value>,
}

impl Journal {
    /// Parses a journal file.
    pub fn parse(text: &str) -> Result<Self, String> {
        let mut events = Vec::new();
        for (index, line) in text.lines().enumerate() {
            if line.trim().is_empty() {
                continue;
            }
            let event: Value = serde_json::from_str(line)
                .map_err(|error| format!("journal line {}: {error}", index + 1))?;
            if event.get("event").and_then(Value::as_str).is_none() {
                return Err(format!(
                    "journal line {}: an event needs an `event` string",
                    index + 1
                ));
            }
            events.push(event);
        }
        Ok(Self { events })
    }

    /// The events grouped by kind, each without its `event` key and
    /// normalized.
    fn grouped(&self, normalizer: &Normalizer) -> BTreeMap<String, Vec<Value>> {
        let mut kinds: BTreeMap<String, Vec<Value>> = BTreeMap::new();
        for event in &self.events {
            let mut event = event.clone();
            let kind = event
                .as_object_mut()
                .and_then(|fields| fields.shift_remove("event"))
                .and_then(|kind| kind.as_str().map(str::to_owned))
                .unwrap_or_default();
            kinds
                .entry(kind.clone())
                .or_default()
                .push(normalize(&kind, &event, normalizer));
        }
        kinds
    }
}

fn without_nulls_sorted(value: &Value) -> Value {
    match value {
        Value::Object(fields) => {
            let mut sorted: Vec<(&String, &Value)> = fields
                .iter()
                .filter(|(_, value)| !value.is_null())
                .collect();
            sorted.sort_by_key(|(key, _)| *key);
            sorted
                .into_iter()
                .map(|(key, value)| (key.clone(), without_nulls_sorted(value)))
                .collect::<Map<String, Value>>()
                .into()
        }
        Value::Array(items) => items.iter().map(without_nulls_sorted).collect(),
        other => other.clone(),
    }
}

/// Normalizes one event of kind `kind`:
///
/// 1. every string goes through the recording's [`Normalizer`];
/// 2. in a `call` event, the text of an error is removed: the kind and the
///    exit code are compared, the wording is not;
/// 3. in a `message` event holding the `init` system message, the keys of
///    [`FAKE_INIT_KEYS`] are removed from its `data`;
/// 4. a key whose value is `null` is removed, at every depth, since Python
///    gives every field of a dataclass a value and Rust leaves an absent
///    `Option` out (in an array, a `null` stays);
/// 5. keys are sorted, so key order is not compared: the Rust driver builds
///    each object from typed fields, in an order of its own.
///
/// A raw message (no `$type`, as the TypeScript driver writes it) loses
/// the keys of [`FAKE_INIT_KEYS`] when it is the `init` system message, and
/// one of a type the Python parser does not know becomes
/// `{"$type": "Unknown", "data": <message>}`, the form of the Rust driver.
pub fn normalize(kind: &str, event: &Value, normalizer: &Normalizer) -> Value {
    let mut event = normalizer.value(event);
    if kind == "call"
        && let Some(error) = event.get_mut("error").and_then(Value::as_object_mut)
    {
        error.shift_remove("message");
    }
    if kind == "message"
        && let Some(message) = event.get_mut("message")
        && message.get("$type").and_then(Value::as_str) == Some("SystemMessage")
        && message.get("subtype").and_then(Value::as_str) == Some("init")
        && let Some(data) = message.get_mut("data").and_then(Value::as_object_mut)
    {
        for key in FAKE_INIT_KEYS {
            data.shift_remove(key);
        }
    }
    if kind == "message"
        && let Some(message) = event.get_mut("message")
        && message.get("$type").is_none()
        && message.get("type").is_some()
    {
        if let Some(fields) = message.as_object_mut()
            && fields.get("type").and_then(Value::as_str) == Some("system")
            && fields.get("subtype").and_then(Value::as_str) == Some("init")
        {
            for key in FAKE_INIT_KEYS {
                fields.shift_remove(key);
            }
        }
        if python_class(message).is_none() {
            let data = message.take();
            *message = serde_json::json!({"$type": "Unknown", "data": data});
        }
    }
    without_nulls_sorted(&event)
}

/// The Python class the Python parser (`message_parser.py`) maps a raw
/// message to, or `None` for a type it skips.
fn python_class(message: &Value) -> Option<&'static str> {
    let kind = message.get("type").and_then(Value::as_str)?;
    let subtype = message.get("subtype").and_then(Value::as_str);
    Some(match (kind, subtype) {
        ("system", Some("hook_started" | "hook_response")) => "HookEventMessage",
        ("system", Some("task_started")) => "TaskStartedMessage",
        ("system", Some("task_progress")) => "TaskProgressMessage",
        ("system", Some("task_notification")) => "TaskNotificationMessage",
        ("system", Some("task_updated")) => "TaskUpdatedMessage",
        ("system", Some("mirror_error")) => "MirrorErrorMessage",
        ("system", _) => "SystemMessage",
        ("user", _) => "UserMessage",
        ("assistant", _) => "AssistantMessage",
        ("result", _) => "ResultMessage",
        ("stream_event", _) => "StreamEvent",
        ("rate_limit_event", _) => "RateLimitEvent",
        ("conversation_reset", _) => "ConversationResetMessage",
        _ => return None,
    })
}

/// The label of a normalized `message` event, before numbering. A raw
/// message is labeled with its Python class.
fn message_label(event: &Value) -> String {
    let message = &event["message"];
    let kind = message
        .get("$type")
        .and_then(Value::as_str)
        .or_else(|| python_class(message))
        .unwrap_or("message");
    match message.get("subtype").and_then(Value::as_str) {
        Some(subtype) => format!("{kind}:{subtype}"),
        None => kind.to_owned(),
    }
}

fn labeled(events: &[Value]) -> Vec<(String, &Value)> {
    let mut seen: BTreeMap<String, usize> = BTreeMap::new();
    events
        .iter()
        .map(|event| {
            let base = message_label(event);
            let count = seen.entry(base.clone()).or_insert(0);
            *count += 1;
            let label = if *count == 1 {
                base
            } else {
                format!("{base}#{count}")
            };
            (label, event)
        })
        .collect()
}

fn compare_messages(python: &[Value], rust: &[Value], found: &mut Vec<Difference>) {
    let python = labeled(python);
    let rust = labeled(rust);
    let python_index: BTreeMap<&str, &Value> = python
        .iter()
        .map(|(label, event)| (label.as_str(), *event))
        .collect();
    let rust_index: BTreeMap<&str, &Value> = rust
        .iter()
        .map(|(label, event)| (label.as_str(), *event))
        .collect();
    let labels: BTreeSet<&str> = python_index
        .keys()
        .chain(rust_index.keys())
        .copied()
        .collect();
    for label in labels {
        let base = format!("journal message {label}");
        match (python_index.get(label), rust_index.get(label)) {
            (Some(left), Some(right)) => {
                let location = |pointer: &str| with_pointer(&base, pointer);
                diff_values(&location, "", left, right, found);
            }
            (left, right) => found.push(Difference::new(base, left.copied(), right.copied())),
        }
    }
    let order = |own: &[(String, &Value)], other: &BTreeMap<&str, &Value>| -> Value {
        own.iter()
            .filter(|(label, _)| other.contains_key(label.as_str()))
            .map(|(label, _)| Value::String(label.clone()))
            .collect()
    };
    let python_order = order(&python, &rust_index);
    let rust_order = order(&rust, &python_index);
    if python_order != rust_order {
        found.push(Difference::new(
            "journal messages".to_owned(),
            Some(&python_order),
            Some(&rust_order),
        ));
    }
}

/// Every difference between the journals of the two sides, by kind.
pub fn compare(python: (&Journal, &Normalizer), rust: (&Journal, &Normalizer)) -> Vec<Difference> {
    let python_kinds = python.0.grouped(python.1);
    let rust_kinds = rust.0.grouped(rust.1);
    let kinds: BTreeSet<&String> = python_kinds.keys().chain(rust_kinds.keys()).collect();
    let empty = Vec::new();
    let mut found = Vec::new();
    for kind in kinds {
        let left = python_kinds.get(kind).unwrap_or(&empty);
        let right = rust_kinds.get(kind).unwrap_or(&empty);
        if kind == "message" {
            compare_messages(left, right, &mut found);
            continue;
        }
        for index in 0..left.len().max(right.len()) {
            let base = format!("journal {kind}[{index}]");
            match (left.get(index), right.get(index)) {
                (Some(left), Some(right)) => {
                    let location = |pointer: &str| with_pointer(&base, pointer);
                    diff_values(&location, "", left, right, &mut found);
                }
                (left, right) => found.push(Difference::new(base, left, right)),
            }
        }
    }
    found
}

/// One leaf of a value: its JSON pointer, its path, and the value (a
/// scalar, or an empty array or object). `$type` keys are not leaves.
type Leaf = (String, Vec<String>, Value);

fn leaves(value: &Value, path: &mut Vec<String>, out: &mut Vec<Leaf>) {
    match value {
        Value::Object(fields) if !fields.is_empty() => {
            for (key, item) in fields {
                if key == "$type" {
                    continue;
                }
                path.push(key.clone());
                leaves(item, path, out);
                path.pop();
            }
        }
        Value::Array(items) if !items.is_empty() => {
            for (index, item) in items.iter().enumerate() {
                path.push(index.to_string());
                leaves(item, path, out);
                path.pop();
            }
        }
        Value::Null => {}
        other => {
            let pointer = path
                .iter()
                .map(|segment| format!("/{}", segment.replace('~', "~0").replace('/', "~1")))
                .collect();
            out.push((pointer, path.clone(), other.clone()));
        }
    }
}

/// The last key of a leaf's path, lowercased and without `_` (so that
/// `model_usage` and `modelUsage` agree), and the array indices after it.
fn leaf_key(path: &[String]) -> (String, &[String]) {
    let is_index =
        |segment: &String| !segment.is_empty() && segment.bytes().all(|byte| byte.is_ascii_digit());
    match path.iter().rposition(|segment| !is_index(segment)) {
        Some(position) => (
            path[position].to_lowercase().replace('_', ""),
            &path[position + 1..],
        ),
        None => (String::new(), path),
    }
}

/// The presence check of a canonical value against the raw value
/// TypeScript handed over: every leaf of `canonical` that `raw` does not
/// hold is a difference at `<base><pointer>`, with the canonical value
/// first and nothing on the raw side. The two forms nest differently (a
/// Python `AssistantMessage` holds `content` where the CLI's JSON holds
/// `message.content`), so a leaf is held when `raw` has the same value
/// under the same last key, compared without case and `_`, with the same
/// indices after it; a string of three characters or more is also held
/// when `raw` has it anywhere, since a typed field may carry a value the
/// CLI's JSON holds under another name. A leaf only `raw` has is not a
/// difference: the raw JSON keeps every field the CLI sent.
pub fn presence(base: &str, canonical: &Value, raw: &Value, found: &mut Vec<Difference>) {
    let mut wanted = Vec::new();
    leaves(canonical, &mut Vec::new(), &mut wanted);
    let mut held = Vec::new();
    leaves(raw, &mut Vec::new(), &mut held);
    for (pointer, path, value) in wanted {
        let (key, indices) = leaf_key(&path);
        let keyed = held.iter().any(|(_, other_path, other)| {
            let (other_key, other_indices) = leaf_key(other_path);
            other_key == key && other_indices == indices && same(&value, other)
        });
        let anywhere = value.as_str().is_some_and(|text| text.chars().count() >= 3)
            && held.iter().any(|(_, _, other)| same(&value, other));
        if !keyed && !anywhere {
            found.push(Difference::new(
                format!("{base}{pointer}"),
                Some(&value),
                None,
            ));
        }
    }
}

/// Compares the messages of a canonical side with those of a raw side.
fn compare_raw_messages(canonical: &[Value], raw: &[Value], found: &mut Vec<Difference>) {
    let canonical = labeled(canonical);
    let raw = labeled(raw);
    let canonical_index: BTreeMap<&str, &Value> = canonical
        .iter()
        .map(|(label, event)| (label.as_str(), *event))
        .collect();
    let raw_index: BTreeMap<&str, &Value> = raw
        .iter()
        .map(|(label, event)| (label.as_str(), *event))
        .collect();
    let labels: BTreeSet<&str> = canonical_index
        .keys()
        .chain(raw_index.keys())
        .copied()
        .collect();
    for label in labels {
        let base = format!("journal message {label}");
        let location = |pointer: &str| with_pointer(&base, pointer);
        match (canonical_index.get(label), raw_index.get(label)) {
            (Some(left), Some(right)) if right["message"].get("$type").is_some() => {
                diff_values(&location, "", left, right, found);
            }
            (Some(left), Some(right)) => {
                presence(
                    &location("/message"),
                    &left["message"],
                    &right["message"],
                    found,
                );
                let (left, right) = (left.get("store_appends"), right.get("store_appends"));
                if left != right {
                    found.push(Difference::new(location("/store_appends"), left, right));
                }
            }
            (left, right) => found.push(Difference::new(base, left.copied(), right.copied())),
        }
    }
    let order = |own: &[(String, &Value)], other: &BTreeMap<&str, &Value>| -> Value {
        own.iter()
            .filter(|(label, _)| other.contains_key(label.as_str()))
            .map(|(label, _)| Value::String(label.clone()))
            .collect()
    };
    let canonical_order = order(&canonical, &raw_index);
    let raw_order = order(&raw, &canonical_index);
    if canonical_order != raw_order {
        found.push(Difference::new(
            "journal messages".to_owned(),
            Some(&canonical_order),
            Some(&raw_order),
        ));
    }
}

/// The field of an event of `kind` that TypeScript hands over raw: the
/// return value of a call, the options of the permission callback.
fn raw_field(kind: &str) -> Option<&'static str> {
    match kind {
        "call" => Some("result"),
        "can_use_tool" => Some("context"),
        _ => None,
    }
}

/// Every difference between a canonical journal (Python's or Rust's) and
/// a raw one (TypeScript's): the canonical value comes first in each
/// difference, the raw one second. Messages and the fields of
/// [`raw_field`] are compared by [`presence`], a field one side lacks
/// entirely as a whole, and everything else exactly, as [`compare`] does.
pub fn compare_raw(
    canonical: (&Journal, &Normalizer),
    raw: (&Journal, &Normalizer),
) -> Vec<Difference> {
    let canonical_kinds = canonical.0.grouped(canonical.1);
    let raw_kinds = raw.0.grouped(raw.1);
    let kinds: BTreeSet<&String> = canonical_kinds.keys().chain(raw_kinds.keys()).collect();
    let empty = Vec::new();
    let mut found = Vec::new();
    for kind in kinds {
        let left = canonical_kinds.get(kind).unwrap_or(&empty);
        let right = raw_kinds.get(kind).unwrap_or(&empty);
        if kind == "message" {
            compare_raw_messages(left, right, &mut found);
            continue;
        }
        for index in 0..left.len().max(right.len()) {
            let base = format!("journal {kind}[{index}]");
            let location = |pointer: &str| with_pointer(&base, pointer);
            let (Some(left), Some(right)) = (left.get(index), right.get(index)) else {
                found.push(Difference::new(base, left.get(index), right.get(index)));
                continue;
            };
            let Some(field) = raw_field(kind) else {
                diff_values(&location, "", left, right, &mut found);
                continue;
            };
            let without = |value: &Value| {
                let mut value = value.clone();
                if let Some(fields) = value.as_object_mut() {
                    fields.shift_remove(field);
                }
                value
            };
            diff_values(&location, "", &without(left), &without(right), &mut found);
            let pointer = format!("/{field}");
            match (left.get(field), right.get(field)) {
                (Some(left), Some(right)) => {
                    presence(&location(&pointer), left, right, &mut found);
                }
                (None, None) => {}
                (left, right) => found.push(Difference::new(location(&pointer), left, right)),
            }
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::{Journal, compare};
    use crate::differential::compare::Normalizer;

    fn journal(events: &[Value]) -> Journal {
        let text: Vec<String> = events.iter().map(Value::to_string).collect();
        Journal::parse(&text.join("\n")).unwrap()
    }

    fn locations(python: &Journal, rust: &Journal) -> Vec<(String, String, String)> {
        let python_normalizer = Normalizer::new(&["/w/python".to_owned()], &[]);
        let rust_normalizer = Normalizer::new(&["/w/rust".to_owned()], &[]);
        compare((python, &python_normalizer), (rust, &rust_normalizer))
            .into_iter()
            .map(|difference| {
                (
                    difference.location,
                    crate::differential::compare::show(difference.python.as_ref()),
                    crate::differential::compare::show(difference.rust.as_ref()),
                )
            })
            .collect()
    }

    #[test]
    fn messages_are_paired_by_label_other_events_by_index_and_kinds_are_not_ordered() {
        let python = journal(&[
            json!({"event": "message", "message": {"$type": "AssistantMessage", "model": "m"}}),
            json!({"event": "can_use_tool", "tool_name": "Bash", "input": {}}),
            json!({"event": "message", "message": {"$type": "SystemMessage", "subtype": "init"}}),
            json!({"event": "message", "message": {"$type": "ResultMessage", "subtype": "success", "result": "a"}}),
            json!({"event": "tool", "tool": "add"}),
        ]);
        let rust = journal(&[
            json!({"event": "can_use_tool", "tool_name": "Bash", "input": {}}),
            json!({"event": "message", "message": {"$type": "SystemMessage", "subtype": "init"}}),
            json!({"event": "message", "message": {"$type": "AssistantMessage", "model": "m"}}),
            json!({"event": "message", "message": {"$type": "Unknown"}}),
            json!({"event": "message", "message": {"$type": "ResultMessage", "subtype": "success", "result": "b"}}),
            json!({"event": "tool", "tool": "add"}),
            json!({"event": "tool", "tool": "sub"}),
        ]);
        assert_eq!(
            locations(&python, &rust),
            [
                (
                    "journal message ResultMessage:success /message/result".to_owned(),
                    "\"a\"".to_owned(),
                    "\"b\"".to_owned()
                ),
                (
                    "journal message Unknown".to_owned(),
                    "<absent>".to_owned(),
                    r#"{"message":{"$type":"Unknown"}}"#.to_owned()
                ),
                (
                    "journal messages".to_owned(),
                    r#"["AssistantMessage","SystemMessage:init","ResultMessage:success"]"#
                        .to_owned(),
                    r#"["SystemMessage:init","AssistantMessage","ResultMessage:success"]"#
                        .to_owned()
                ),
                (
                    "journal tool[1]".to_owned(),
                    "<absent>".to_owned(),
                    r#"{"tool":"sub"}"#.to_owned()
                ),
            ]
        );
    }

    #[test]
    fn normalization_drops_nulls_error_text_and_fake_init_keys_and_ignores_key_order() {
        let python = journal(&[
            json!({"event": "message", "message": {
                "$type": "SystemMessage", "subtype": "init",
                "data": {"cwd": "/w/python/a", "fake_pid": 1, "fake_args": ["--x"], "model": "m"},
            }}),
            json!({"event": "call", "step": 0, "method": "interrupt",
                   "error": {"kind": "control", "exit_code": null, "message": "refused"}}),
            json!({"event": "can_use_tool", "input": {"b": 1, "a": [null]},
                   "context": {"signal": null, "title": null}}),
        ]);
        let rust = journal(&[
            json!({"event": "message", "message": {
                "$type": "SystemMessage", "subtype": "init",
                "data": {"model": "m", "cwd": "/w/rust/a", "fake_pid": 2},
            }}),
            json!({"event": "call", "step": 0, "method": "interrupt",
                   "error": {"kind": "control", "message": "Control request failed: refused"}}),
            json!({"event": "can_use_tool", "input": {"a": [null], "b": 1}, "context": {}}),
        ]);
        assert_eq!(locations(&python, &rust), []);

        let rust = journal(&[
            json!({"event": "message", "message": {
                "$type": "SystemMessage", "subtype": "init", "data": {"model": "m", "cwd": "/w/rust/a"},
            }}),
            json!({"event": "call", "step": 0, "method": "interrupt", "error": {"kind": "process"}}),
            json!({"event": "can_use_tool", "input": {"a": [], "b": 1}, "context": {}}),
        ]);
        assert_eq!(
            locations(&python, &rust),
            [
                (
                    "journal call[0] /error/kind".to_owned(),
                    "\"control\"".to_owned(),
                    "\"process\"".to_owned()
                ),
                (
                    "journal can_use_tool[0] /input/a".to_owned(),
                    "[null]".to_owned(),
                    "[]".to_owned()
                ),
            ]
        );
    }

    #[test]
    fn a_journal_line_without_an_event_is_rejected() {
        let error = Journal::parse("{\"message\": {}}").unwrap_err();
        assert!(error.contains("line 1"), "{error}");
        assert!(Journal::parse("not json").is_err());
    }
}
