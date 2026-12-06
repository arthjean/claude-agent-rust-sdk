//! Handlers of the control requests the CLI sends: tool permission, hook
//! callbacks, and messages for the in-process MCP servers.
//!
//! The handlers differ from upstream in one deliberate way: every request
//! that is not cancelled is answered, one without a request id with an
//! error that carries no id, as the TypeScript SDK answers it, and a
//! malformed one with an error that names what is missing
//! (`Missing required field in can_use_tool request: 'input'`), where
//! upstream answers the bare `KeyError` text or, for a request without
//! `request` or `subtype`, nothing at all
//! (`[behavior.malformed-control-request-body]`). A panic of an application
//! callback is answered with the message of the panic, as an exception is
//! answered with its text.

use std::panic::AssertUnwindSafe;
use std::sync::Arc;

use futures_util::FutureExt;
use serde::Serialize;
use serde_json::{Value, json};
use tokio::sync::oneshot;

use super::Shared;
use crate::message_parser::{Keys, Reads, extra_keys};
use crate::types::{
    HookContext, HookInput, HookOutput, PermissionResult, PermissionUpdate, ToolPermissionContext,
};

const MISSING_PERMISSION_CALLBACK: &str = "canUseTool callback is not provided";

/// Starts one handler task for a control request and tracks it by request
/// id, so a cancel request can abort it, and with the other tasks of the
/// session, so closing stops it even when a later request reused its id.
///
/// A cancelled handler writes no response: the CLI has already abandoned
/// the request. Cancellation stops the application callback only; once the
/// callback has answered, the response is written in full. For an
/// `mcp_message`, it stops only the wait: an in-process server keeps running
/// the tool to its end, as the Python SDK does.
///
/// The id is echoed in the response as it came, whatever its JSON type, as
/// upstream echoes `request["request_id"]`; handlers are tracked by its
/// JSON text, so `5` and `"5"` stay two requests, as two keys of a Python
/// dictionary do.
pub(super) fn spawn(shared: &Arc<Shared>, frame: Value) {
    let Some(id) = frame.get("request_id").cloned() else {
        answer_without_id(shared);
        return;
    };
    let request_id = id.to_string();
    let (cancel, cancelled) = oneshot::channel::<()>();
    let number = {
        let mut state = shared.state();
        if state.closed {
            return;
        }
        let number = state.next_handler;
        state.next_handler += 1;
        state.inflight.insert(request_id.clone(), (number, cancel));
        number
    };
    let tracker = Arc::clone(shared);
    let shared = Arc::clone(shared);
    let task = crate::caller_context::spawn(async move {
        let request = frame.get("request").cloned().unwrap_or(Value::Null);
        let outcome = tokio::select! {
            biased;
            Ok(()) = cancelled => None,
            outcome = AssertUnwindSafe(answer(&shared, &request)).catch_unwind() => Some(outcome),
        };
        {
            let mut state = shared.state();
            if state
                .inflight
                .get(&request_id)
                .is_some_and(|(owner, _)| *owner == number)
            {
                state.inflight.remove(&request_id);
            }
        }
        let Some(outcome) = outcome else {
            return;
        };
        let response = match outcome {
            Ok(Ok(response)) => {
                let frame = SuccessFrame {
                    kind: "control_response",
                    response: Success {
                        subtype: "success",
                        request_id: &id,
                        response,
                    },
                };
                write_answer(&shared, &request_id, &frame).await;
                return;
            }
            Ok(Err(error)) => json!({
                "subtype": "error",
                "request_id": id,
                "error": error,
            }),
            Err(panic) => json!({
                "subtype": "error",
                "request_id": id,
                "error": panic_text(panic.as_ref()),
            }),
        };
        let frame = json!({"type": "control_response", "response": response});
        write_answer(&shared, &request_id, &frame).await;
    });
    let mut state = tracker.state();
    if state.closed {
        task.abort();
    } else {
        state.tasks.retain(|task| !task.is_finished());
        state.tasks.push(task.abort_handle());
    }
}

/// The payload of a success answer: a JSON value, or a hook output,
/// serialized straight into the frame so its key order (the order of a
/// [`HookOutput::Raw`], the declaration order of a typed output) survives
/// without the `preserve-order` feature.
#[derive(Serialize)]
#[serde(untagged)]
enum Answer {
    Value(Value),
    Hook(Box<HookOutput>),
}

/// A success `control_response` frame, serialized straight to its text.
#[derive(Serialize)]
struct SuccessFrame<'a> {
    #[serde(rename = "type")]
    kind: &'static str,
    response: Success<'a>,
}

#[derive(Serialize)]
struct Success<'a> {
    subtype: &'static str,
    request_id: &'a Value,
    response: Answer,
}

/// Writes the answer to a control request.
async fn write_answer(shared: &Shared, request_id: &str, frame: &impl Serialize) {
    let written = match serde_json::to_string(frame) {
        Ok(text) => shared.write_text(text).await,
        Err(error) => {
            tracing::error!("Cannot serialize the answer to control request {request_id}: {error}");
            return;
        }
    };
    if let Err(error) = written {
        tracing::debug!("Could not answer control request {request_id}: {error}");
    }
}

/// The error text a control request without a request id is answered with.
const MISSING_REQUEST_ID: &str = "Control request has no request_id";

/// Answers a control request that has no request id with an error that
/// carries none, as the TypeScript SDK 0.3.335 answers it under an
/// undefined id, so the CLI is told the request was not served. The
/// request runs no handler: without an id it can be neither cancelled nor
/// matched.
fn answer_without_id(shared: &Arc<Shared>) {
    tracing::warn!("Answering a control request without a request id with an error");
    if shared.state().closed {
        return;
    }
    let writer = Arc::clone(shared);
    let task = crate::caller_context::spawn(async move {
        let frame = json!({
            "type": "control_response",
            "response": {"subtype": "error", "error": MISSING_REQUEST_ID},
        });
        if let Err(error) = writer.write_frame(&frame).await {
            tracing::debug!("Could not answer a control request without a request id: {error}");
        }
    });
    let mut state = shared.state();
    if state.closed {
        task.abort();
    } else {
        state.tasks.retain(|task| !task.is_finished());
        state.tasks.push(task.abort_handle());
    }
}

/// The text of a panic, as upstream answers with `str(e)` of an exception:
/// the message of `panic!`, or a fixed text for a payload that is not one.
fn panic_text(payload: &(dyn std::any::Any + Send)) -> String {
    crate::error::panic_message(payload)
        .unwrap_or_else(|| "The control request handler panicked".to_owned())
}

/// Aborts the handler of a control request, if it is still running.
pub(super) fn cancel(shared: &Shared, frame: &Value) {
    let Some(request_id) = frame.get("request_id").map(Value::to_string) else {
        return;
    };
    if let Some((_, cancel)) = shared.state().inflight.remove(&request_id) {
        let _ = cancel.send(());
    }
}

async fn answer(shared: &Shared, request: &Value) -> Result<Answer, String> {
    match request.get("subtype").and_then(Value::as_str) {
        Some("can_use_tool") => can_use_tool(shared, request).await.map(Answer::Value),
        Some("hook_callback") => hook_callback(shared, request).await,
        Some("mcp_message") => mcp_message(shared, request).await.map(Answer::Value),
        Some(subtype) => Err(format!("Unsupported control request subtype: {subtype}")),
        None => Err(format!(
            "Unsupported control request subtype: {}",
            request.get("subtype").unwrap_or(&Value::Null)
        )),
    }
}

fn required<'a>(request: &'a Value, subtype: &str, field: &str) -> Result<&'a Value, String> {
    request
        .get(field)
        .ok_or_else(|| format!("Missing required field in {subtype} request: '{field}'"))
}

/// The keys of a `can_use_tool` request that [`ToolPermissionContext`] or
/// the callback arguments type; any other key, and a typed key of another
/// JSON type, goes to [`ToolPermissionContext::extra`].
const PERMISSION_REQUEST_KEYS: Keys = &[
    ("subtype", Reads::Any),
    ("tool_name", Reads::Any),
    ("input", Reads::Any),
    ("permission_suggestions", Reads::List),
    ("tool_use_id", Reads::Str),
    ("agent_id", Reads::Str),
    ("blocked_path", Reads::Str),
    ("decision_reason", Reads::Str),
    ("title", Reads::Str),
    ("display_name", Reads::Str),
    ("description", Reads::Str),
];

/// Reads the request in upstream's order: `input` first, then the
/// callback, then `tool_name`, so the same malformed request is refused for
/// the same reason.
async fn can_use_tool(shared: &Shared, request: &Value) -> Result<Value, String> {
    let original_input = required(request, "can_use_tool", "input")?.clone();
    let callback = shared
        .config
        .can_use_tool
        .as_ref()
        .ok_or_else(|| MISSING_PERMISSION_CALLBACK.to_owned())?;
    let tool_name = required(request, "can_use_tool", "tool_name")?
        .as_str()
        .ok_or_else(|| "Invalid can_use_tool request: 'tool_name' must be a string".to_owned())?;
    let suggestions = match request.get("permission_suggestions") {
        Some(Value::Array(suggestions)) => suggestions
            .iter()
            .map(PermissionUpdate::from_wire)
            .collect::<Result<Vec<_>, _>>()
            .map_err(|error| error.to_string())?,
        _ => Vec::new(),
    };
    let text = |field: &str| {
        request
            .get(field)
            .and_then(Value::as_str)
            .map(str::to_owned)
    };
    let context = ToolPermissionContext {
        suggestions,
        tool_use_id: text("tool_use_id"),
        agent_id: text("agent_id"),
        blocked_path: text("blocked_path"),
        decision_reason: text("decision_reason"),
        title: text("title"),
        display_name: text("display_name"),
        description: text("description"),
        extra: request
            .as_object()
            .map(|request| extra_keys(request, PERMISSION_REQUEST_KEYS))
            .unwrap_or_default(),
    };

    let decision = callback
        .call(tool_name.to_owned(), original_input.clone(), context)
        .await
        .map_err(|error| error.to_string())?;
    Ok(match decision {
        PermissionResult::Allow {
            updated_input,
            updated_permissions,
        } => {
            let mut response = json!({
                "behavior": "allow",
                "updatedInput": updated_input.unwrap_or(original_input),
            });
            if let Some(permissions) = updated_permissions
                .as_deref()
                .and_then(permission_updates_to_wire)
            {
                response["updatedPermissions"] = Value::Array(permissions);
            }
            response
        }
        PermissionResult::Deny { message, interrupt } => {
            let message = if is_blank(&message) {
                format!("Permission to use {tool_name} has been denied.")
            } else {
                message
            };
            let mut response = json!({"behavior": "deny", "message": message});
            if interrupt {
                response["interrupt"] = Value::Bool(true);
            }
            response
        }
    })
}

/// Whether a deny message is blank: empty, or only characters Python's
/// `str.isspace` counts as whitespace. That is `char::is_whitespace` plus the
/// separators U+001C to U+001F, so a message blank to the upstream branch
/// `fix/empty-deny-message` (`5446296`) is blank here too.
fn is_blank(message: &str) -> bool {
    message
        .chars()
        .all(|character| character.is_whitespace() || ('\u{1c}'..='\u{1f}').contains(&character))
}

/// Converts the permission updates of an allow decision, all or none.
///
/// Returns `None`, and logs a warning, when any update cannot be converted:
/// the one that failed may be a restriction the others were meant to come
/// with.
fn permission_updates_to_wire(updates: &[PermissionUpdate]) -> Option<Vec<Value>> {
    let mut wire = Vec::with_capacity(updates.len());
    for (index, update) in updates.iter().enumerate() {
        match update.to_wire() {
            Ok(value) => wire.push(value),
            Err(error) => {
                tracing::warn!(
                    "The can_use_tool callback allowed the tool call, but none of its \
                     permission updates were applied, because updated_permissions[{index}] \
                     cannot be sent: {error}"
                );
                return None;
            }
        }
    }
    Some(wire)
}

async fn hook_callback(shared: &Shared, request: &Value) -> Result<Answer, String> {
    let raw_id = required(request, "hook_callback", "callback_id")?;
    let callback = raw_id
        .as_str()
        .and_then(|callback_id| shared.config.hook_callbacks.get(callback_id))
        .ok_or_else(|| {
            let shown = raw_id
                .as_str()
                .map_or_else(|| raw_id.to_string(), str::to_owned);
            format!("No hook callback found for ID: {shown}")
        })?;
    let input = HookInput::from_wire(request.get("input").cloned().unwrap_or(Value::Null));
    let tool_use_id = request
        .get("tool_use_id")
        .and_then(Value::as_str)
        .map(str::to_owned);
    let output = callback
        .call(input, tool_use_id, HookContext::default())
        .await
        .map_err(|error| error.to_string())?;
    output
        .try_to_wire()
        .map_err(|error| format!("Cannot serialize the hook output: {error}"))?;
    Ok(Answer::Hook(Box::new(output)))
}

async fn mcp_message(shared: &Shared, request: &Value) -> Result<Value, String> {
    let server_name = request
        .get("server_name")
        .and_then(Value::as_str)
        .filter(|name| !name.is_empty());
    let message = request
        .get("message")
        .filter(|message| message.as_object().is_some_and(|fields| !fields.is_empty()));
    let (Some(server_name), Some(message)) = (server_name, message) else {
        return Err("Missing server_name or message for MCP request".to_owned());
    };
    let response = shared.config.mcp.handle(server_name, message).await;
    Ok(json!({"mcp_response": response}))
}
