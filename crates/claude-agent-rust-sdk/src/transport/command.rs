//! Construction of the CLI argument vector from the session options.
//!
//! The arguments differ from the upstream Python SDK in deliberate ways,
//! each recorded in `parity/differences.toml`:
//!
//! - every typed option value is bound to its flag in one argument,
//!   `--flag=value`, as the TypeScript SDK sends it: CLI 2.1.335 scans its
//!   raw arguments for flags such as `--ignore-persisted-trust`, so a value
//!   sent as a separate argument could switch one on. Python sends two
//!   arguments. The exceptions keep two arguments: the fixed `stream-json`
//!   values of `--output-format` and `--input-format`, the system prompt
//!   that a transport the application built still writes (see the next
//!   item), and the JSON-or-path flags `--settings`, `--mcp-config` and
//!   `--system-prompt-file` and the extra args, whose value goes in the
//!   equals form only when it is longer than one character and starts with
//!   `-`, so a lone `-` stays a separate argument (TypeScript's rule, which
//!   Python's comment says it mirrors);
//! - for a CLI the session starts, the system prompt and the append text
//!   of a preset are left off the command line (no `--system-prompt`, not
//!   even the empty one Python sends when it is unset, and no
//!   `--append-system-prompt`): the session sends them in the initialize
//!   request, as the TypeScript SDK 0.3.335 does, so a prompt longer than
//!   the command-line limits of Linux (128 KiB for one argument) and
//!   Windows (32,767 characters) still starts the CLI, and the prompt stays
//!   off the process list. CLI 2.1.110 is the first to read them there
//!   (`docs/validation/system-prompt-over-initialize.md`). A prompt file
//!   keeps `--system-prompt-file`, which TypeScript has no form for, and a
//!   [`SubprocessTransport`](crate::SubprocessTransport) the application
//!   builds writes the prompt as Python does (`[wire.system-prompt-*]`);
//! - the `sandbox` option is merged into the `sandbox` block of the
//!   settings, key by key, where upstream replaces the whole block, so a
//!   restriction written in the settings still applies; and with no
//!   `settings` option, a `settings` entry of `extra_args` is the base of
//!   that merge and is not sent again, where upstream sends a second
//!   `--settings` that replaces the first. Both are ported from the
//!   upstream branch `fix/merge-sandbox-settings` (`2d18c32`), not yet on an
//!   upstream tag (the `[wire.sandbox-merge-*]` and
//!   `[wire.sandbox-extra-args-*]` entries);
//! - an enabled sandbox gets `failIfUnavailable: true` unless the option or
//!   the settings set it, and a settings file path combined with the
//!   `sandbox` option is refused before the CLI starts, as the TypeScript
//!   SDK does: both fail closed on a security control, where Python lets
//!   the CLI run commands unsandboxed;
//! - `max_thinking_tokens` 0 with no `thinking` option sends
//!   `--thinking=disabled`, as TypeScript does, which an inherited
//!   `MAX_THINKING_TOKENS` cannot override, where Python sends
//!   `--max-thinking-tokens 0`;
//! - with [`McpServersDelivery::Initialize`](crate::McpServersDelivery),
//!   which a CLI the SDK starts uses unless the delivery is set or
//!   `extra_args` holds `sdk-url`, the servers of a map other than the
//!   in-process ones are left out of
//!   `--mcp-config` and `--await-initialize` is added, so the CLI reads
//!   them from the initialize request, as the TypeScript SDK does since
//!   0.3.333, and their secrets stay off the command line
//!   (`[wire.mcp-servers-over-initialize-*]`);
//! - a whole-dollar budget is written as a float (`5.0`), since the option
//!   is an `f64`, where Python writes the `int` it was given
//!   (`[wire.budget-integer-spelling]`).
//!
//! Values are otherwise written as Python writes them: the budget as
//! `str(float)` writes it, and the JSON of `--mcp-config`, `--json-schema`
//! and a merged `--settings` as `json.dumps` writes it.

use std::ffi::{OsStr, OsString};

use serde_json::{Map, Value};

use super::python_text;
use crate::cli::Platform;
use crate::error::{Error, Result};
use crate::json_map::RemoveKey;
use crate::types::options::Launch;
use crate::types::{
    ClaudeAgentOptions, McpServers, SdkPluginType, Skills, SystemPrompt, ThinkingConfig, Tools,
};

const CMD_EXE_METACHARACTERS: &str = "&|<>^%!\"";
const SKILL_TOOL: &str = "Skill";
const DEFAULT_SKILL_SETTING_SOURCES: [&str; 2] = ["user", "project"];
const BYTE_ORDER_MARK: char = '\u{feff}';

pub(crate) fn build_arguments(
    options: &ClaudeAgentOptions,
    platform: Platform,
    launch: Launch,
) -> Result<Vec<OsString>> {
    let mut arguments = Arguments::default();
    arguments.pair("--output-format", "stream-json");
    arguments.flag("--verbose");

    match (&options.system_prompt, launch) {
        (Some(SystemPrompt::File(file)), _) => {
            arguments.unless_dashed("--system-prompt-file", &file.path);
        }
        (_, Launch::Session) => {}
        (None, Launch::Application) => arguments.pair("--system-prompt", ""),
        (Some(SystemPrompt::Text(text)), Launch::Application) => {
            arguments.pair("--system-prompt", text);
        }
        (Some(SystemPrompt::Custom(custom)), Launch::Application) => {
            arguments.pair("--system-prompt", &custom.prompt);
        }
        (Some(SystemPrompt::Preset(preset)), Launch::Application) => {
            if let Some(append) = &preset.append {
                arguments.pair("--append-system-prompt", append);
            }
        }
    }

    match &options.tools {
        None => {}
        Some(Tools::List(names)) => arguments.bound("--tools", names.join(",")),
        Some(Tools::Preset(_)) => arguments.bound("--tools", "default"),
    }

    let (allowed_tools, setting_sources) = apply_skills_defaults(options)?;
    if !allowed_tools.is_empty() {
        arguments.bound("--allowedTools", allowed_tools.join(","));
    }

    if let Some(max_turns) = options.max_turns.filter(|turns| *turns != 0) {
        arguments.bound("--max-turns", max_turns.to_string());
    }
    if let Some(budget) = options.max_budget_usd {
        arguments.bound("--max-budget-usd", python_text::float(budget));
    }
    if !options.disallowed_tools.is_empty() {
        arguments.bound("--disallowedTools", options.disallowed_tools.join(","));
    }
    if let Some(task_budget) = &options.task_budget {
        arguments.bound("--task-budget", task_budget.total.to_string());
    }
    if let Some(model) = non_empty(options.model.as_deref()) {
        arguments.bound("--model", model);
    }
    if let Some(model) = non_empty(options.fallback_model.as_deref()) {
        arguments.bound("--fallback-model", model);
    }
    if !options.betas.is_empty() {
        let betas: Vec<&str> = options.betas.iter().map(|beta| beta.as_str()).collect();
        arguments.bound("--betas", betas.join(","));
    }
    let prompt_tool = non_empty(options.permission_prompt_tool_name.as_deref())
        .or_else(|| options.can_use_tool.is_some().then_some("stdio"));
    if let Some(tool) = prompt_tool {
        arguments.bound("--permission-prompt-tool", tool);
    }
    if let Some(mode) = &options.permission_mode
        && !mode.as_str().is_empty()
    {
        arguments.bound("--permission-mode", mode.as_str());
    }
    if options.continue_conversation {
        arguments.flag("--continue");
    }

    if let Some(resume) = non_empty(options.resume.as_deref()) {
        reject_cmd_metacharacters("resume", resume, platform)?;
        arguments.flag(format!("--resume={resume}"));
    }
    if let Some(session_id) = non_empty(options.session_id.as_deref()) {
        reject_cmd_metacharacters("session_id", session_id, platform)?;
        arguments.flag(format!("--session-id={session_id}"));
    }

    if let Some(settings) = build_settings_value(options)?
        && !settings.is_empty()
    {
        arguments.unless_dashed("--settings", settings);
    }

    for directory in &options.add_dirs {
        arguments.bound("--add-dir", directory);
    }

    match &options.mcp_servers {
        McpServers::Map(_) => {
            let split = options.mcp_servers.split(options.mcp_delivery(launch));
            if !split.argv.is_empty() {
                let config = serde_json::json!({ "mcpServers": split.argv });
                arguments.unless_dashed("--mcp-config", python_text::json(&config));
            }
            if !split.initialize.is_empty() {
                arguments.flag("--await-initialize");
            }
        }
        McpServers::Json(json) => {
            if !json.is_empty() {
                arguments.unless_dashed("--mcp-config", json);
            }
        }
        McpServers::Path(path) => {
            if !path.as_os_str().is_empty() {
                arguments.unless_dashed("--mcp-config", path);
            }
        }
    }

    if options.include_partial_messages {
        arguments.flag("--include-partial-messages");
    }
    if options.include_hook_events {
        arguments.flag("--include-hook-events");
    }
    if options.strict_mcp_config {
        arguments.flag("--strict-mcp-config");
    }
    if options.fork_session {
        arguments.flag("--fork-session");
    }

    if let Some(at) = non_empty(options.resume_session_at.as_deref()) {
        reject_cmd_metacharacters("resume_session_at", at, platform)?;
        arguments.flag(format!("--resume-session-at={at}"));
    }
    if let Some(drops) = options.resume_drops_turn.as_deref() {
        reject_cmd_metacharacters("resume_drops_turn", drops, platform)?;
        arguments.flag(format!("--resume-drops-turn={drops}"));
    }

    if options.session_store.is_some() {
        arguments.flag("--session-mirror");
    }

    if let Some(sources) = &setting_sources {
        arguments.flag(format!("--setting-sources={}", sources.join(",")));
    }

    for plugin in &options.plugins {
        match &plugin.kind {
            SdkPluginType::Local => arguments.bound("--plugin-dir", &plugin.path),
            other => {
                return Err(Error::config(format!("Unsupported plugin type: {other}")));
            }
        }
    }

    for (flag, value) in &options.extra_args {
        if flag == "settings" && options.sandbox.is_some() {
            continue;
        }
        match value {
            None => arguments.flag(format!("--{flag}")),
            Some(value) => arguments.unless_dashed(&format!("--{flag}"), value),
        }
    }

    match &options.thinking {
        Some(ThinkingConfig::Adaptive { display }) => {
            arguments.bound("--thinking", "adaptive");
            if let Some(display) = display {
                arguments.bound("--thinking-display", display.as_str());
            }
        }
        Some(ThinkingConfig::Enabled {
            budget_tokens,
            display,
        }) => {
            arguments.bound("--max-thinking-tokens", budget_tokens.to_string());
            if let Some(display) = display {
                arguments.bound("--thinking-display", display.as_str());
            }
        }
        Some(ThinkingConfig::Disabled) => arguments.bound("--thinking", "disabled"),
        None => match options.max_thinking_tokens {
            Some(0) => arguments.bound("--thinking", "disabled"),
            Some(tokens) => arguments.bound("--max-thinking-tokens", tokens.to_string()),
            None => {}
        },
    }

    if let Some(effort) = &options.effort {
        arguments.bound("--effort", effort.as_str());
    }

    if let Some(Value::Object(format)) = &options.output_format
        && format.get("type").and_then(Value::as_str) == Some("json_schema")
        && let Some(schema) = format.get("schema").filter(|schema| !schema.is_null())
    {
        arguments.bound("--json-schema", python_text::json(schema));
    }

    arguments.pair("--input-format", "stream-json");
    Ok(arguments.0)
}

#[derive(Default)]
struct Arguments(Vec<OsString>);

impl Arguments {
    fn flag(&mut self, flag: impl Into<OsString>) {
        self.0.push(flag.into());
    }

    /// Two arguments: the flag, then its value. Kept for the fixed
    /// `stream-json` values and the system prompt, which the control epic
    /// moves to the initialize request.
    fn pair(&mut self, flag: impl Into<OsString>, value: impl Into<OsString>) {
        self.0.push(flag.into());
        self.0.push(value.into());
    }

    /// One argument, `--flag=value`, so the CLI can never read the value as
    /// a flag of its own (its raw-argument scans included).
    fn bound(&mut self, flag: &str, value: impl AsRef<OsStr>) {
        let mut argument = OsString::from(flag);
        argument.push("=");
        argument.push(value);
        self.0.push(argument);
    }

    /// The rule of the TypeScript SDK's `ib` for the JSON-or-path flags and
    /// the extra args: two arguments, unless the value is longer than one
    /// character and starts with `-`, which then goes in the equals form. A
    /// lone `-` stays a separate argument, the stdin convention.
    fn unless_dashed(&mut self, flag: &str, value: impl AsRef<OsStr>) {
        let value = value.as_ref();
        let bytes = value.as_encoded_bytes();
        if bytes.len() > 1 && bytes.first() == Some(&b'-') {
            self.bound(flag, value);
        } else {
            self.pair(flag, value);
        }
    }
}

fn non_empty(value: Option<&str>) -> Option<&str> {
    value.filter(|value| !value.is_empty())
}

fn apply_skills_defaults(
    options: &ClaudeAgentOptions,
) -> Result<(Vec<String>, Option<Vec<String>>)> {
    let mut allowed_tools = options.allowed_tools.clone();
    let mut setting_sources: Option<Vec<String>> = options.setting_sources.as_ref().map(|list| {
        list.iter()
            .map(|source| source.as_str().to_owned())
            .collect()
    });

    let Some(skills) = &options.skills else {
        return Ok((allowed_tools, setting_sources));
    };

    match skills {
        Skills::All => {
            if !allowed_tools.iter().any(|tool| tool == SKILL_TOOL) {
                allowed_tools.push(SKILL_TOOL.to_owned());
            }
        }
        Skills::List(names) => {
            for name in names {
                validate_skill_name(name)?;
                let pattern = format!("{SKILL_TOOL}({name})");
                if !allowed_tools.contains(&pattern) {
                    allowed_tools.push(pattern);
                }
            }
        }
    }

    if setting_sources.is_none() {
        setting_sources = Some(
            DEFAULT_SKILL_SETTING_SOURCES
                .iter()
                .map(|source| (*source).to_owned())
                .collect(),
        );
    }
    Ok((allowed_tools, setting_sources))
}

pub(crate) fn validate_skill_name(name: &str) -> Result<()> {
    if name.trim().is_empty() {
        return Err(Error::config("Skill names must be non-empty strings"));
    }
    if name != name.trim() {
        return Err(Error::config(format!(
            "Invalid skill name {name:?}: leading or trailing whitespace can never match - the \
             Skill tool trims the invoked name."
        )));
    }
    if name.chars().any(is_invalid_skill_character) {
        return Err(Error::config(format!(
            "Invalid skill name {name:?}: parentheses, commas, control characters, and \
             byte-order marks are not allowed. Names match the skill's directory name, or \
             'plugin:skill' for plugin-qualified skills."
        )));
    }
    if name == "*" {
        return Err(Error::config(
            "Invalid skill name '*': use Skills::All to enable every skill.",
        ));
    }
    if name.ends_with(":*") || name.ends_with(" *") || name.ends_with("__*") {
        return Err(Error::config(format!(
            "Invalid skill name {name:?}: wildcard-suffix names are not allowed; list each skill \
             by its exact name."
        )));
    }
    if name.starts_with('/') {
        return Err(Error::config(format!(
            "Invalid skill name {name:?}: skill names may not start with '/'. The skills option \
             takes the canonical name, not the slash-command form."
        )));
    }
    if name.contains("\\\\") {
        return Err(Error::config(format!(
            "Invalid skill name {name:?}: consecutive backslashes are not allowed - the per-rule \
             parser collapses them, so the rule would name a different skill."
        )));
    }
    if name.ends_with('\\') {
        return Err(Error::config(format!(
            "Invalid skill name {name:?}: names may not end with an unpaired backslash."
        )));
    }
    Ok(())
}

fn is_invalid_skill_character(character: char) -> bool {
    matches!(character, '(' | ')' | ',' | BYTE_ORDER_MARK)
        || matches!(u32::from(character), 0x00..=0x1f | 0x7f..=0x9f)
}

pub(crate) fn reject_cmd_metacharacters(
    option_name: &str,
    value: &str,
    platform: Platform,
) -> Result<()> {
    if platform != Platform::Windows {
        return Ok(());
    }
    let mut bad: Vec<char> = value
        .chars()
        .filter(|character| {
            CMD_EXE_METACHARACTERS.contains(*character) || matches!(character, '\r' | '\n')
        })
        .collect();
    bad.sort_unstable();
    bad.dedup();
    if bad.is_empty() {
        return Ok(());
    }
    Err(Error::config(format!(
        "{option_name} value {value:?} contains characters that are unsafe to pass on a Windows \
         command line: {bad:?}"
    )))
}

/// Builds the `--settings` value, merging the `sandbox` option into the
/// `sandbox` block of the settings when the option is set.
///
/// With a `sandbox` option and no `settings` option, the `settings` entry of
/// `extra_args` is the base, and [`build_arguments`] does not send it as a
/// flag of its own: the CLI reads only the last `--settings`, so a second
/// one would replace the merged value.
///
/// A base that is not inline JSON is a settings file path, which cannot be
/// combined with the `sandbox` option: the pair is refused before the CLI
/// starts, and the file is not read, as the TypeScript SDK 0.3.335 does.
/// Python reads the file and replaces its whole `sandbox` block, so a
/// `failIfUnavailable` the file sets is dropped without a word.
fn build_settings_value(options: &ClaudeAgentOptions) -> Result<Option<String>> {
    let Some(sandbox) = &options.sandbox else {
        return Ok(options.settings.clone());
    };
    let base = options.settings.as_deref().or_else(|| {
        options
            .extra_args
            .get("settings")
            .and_then(Option::as_deref)
    });
    let mut settings = match base.map(str::trim) {
        None => Map::new(),
        Some(inline) if inline.starts_with('{') && inline.ends_with('}') => {
            parse_settings_object(inline).map_err(settings_error)?
        }
        Some(_) => {
            return Err(Error::config(
                "Cannot use both a settings file path and the sandbox option: settings names a \
                 file, and sandbox would replace its sandbox block. Put the sandbox \
                 configuration in the settings file, or pass settings as inline JSON.",
            ));
        }
    };
    let sandbox =
        serde_json::to_value(sandbox).map_err(|error| settings_error(error.to_string()))?;
    let Value::Object(sandbox) = sandbox else {
        return Err(settings_error("sandbox must be a JSON object".to_owned()));
    };
    let enabled = sandbox.get("enabled") == Some(&Value::Bool(true));
    let slot = settings.entry("sandbox").or_insert(Value::Null);
    let base = std::mem::take(slot);
    let mut merged = merge_sandbox_settings(base, sandbox);
    if enabled && !merged.contains_key("failIfUnavailable") {
        merged.insert("failIfUnavailable".to_owned(), Value::Bool(true));
    }
    *slot = Value::Object(merged);
    Ok(Some(python_text::json(&Value::Object(settings))))
}

/// Lists of a sandbox block, by dotted path, that the `sandbox` option adds
/// to instead of replacing: the settings' items first, then the option's,
/// with repeated strings dropped. The option's list replaces every other
/// list, since combining an allow-list, `excludedCommands` or an
/// `ignoreViolations` list would allow, exempt or hide more than the option
/// chose. Copied from the upstream branch `fix/merge-sandbox-settings`
/// (`2d18c32`).
const SANDBOX_COMBINED_LISTS: [&str; 5] = [
    "filesystem.denyRead",
    "filesystem.denyWrite",
    "network.deniedDomains",
    "credentials.files",
    "credentials.envVars",
];

/// Objects of a sandbox block that the `sandbox` option replaces whole
/// instead of merging key by key: each describes one ripgrep command or one
/// certificate and key pair, which must not mix halves from two places.
const SANDBOX_REPLACED_WHOLE: [&str; 2] = ["ripgrep", "network.tlsTerminate"];

/// Returns `base` followed by `option`, dropping a repeated string, number,
/// boolean or `null` (the items a JavaScript `Set` folds) and keeping every
/// object and list, such as credential objects.
fn combine_sandbox_lists(base: Vec<Value>, option: Vec<Value>) -> Vec<Value> {
    let mut seen: Vec<Value> = Vec::new();
    base.into_iter()
        .chain(option)
        .filter(|item| match item {
            Value::Object(_) | Value::Array(_) => true,
            scalar if seen.contains(scalar) => false,
            scalar => {
                seen.push(scalar.clone());
                true
            }
        })
        .collect()
}

/// Merges the `sandbox` option over a block of the settings: objects merge
/// key by key (except those of [`SANDBOX_REPLACED_WHOLE`]), the lists of
/// [`SANDBOX_COMBINED_LISTS`] are combined, and any other key the option
/// sets replaces the settings' value. A `base` that is not an object counts
/// as empty.
fn merge_sandbox_block(base: Value, option: Map<String, Value>, path: &str) -> Map<String, Value> {
    let mut merged = match base {
        Value::Object(base) => base,
        _ => Map::new(),
    };
    for (key, value) in option {
        let key_path = if path.is_empty() {
            key.clone()
        } else {
            format!("{path}.{key}")
        };
        let Some(slot) = merged.get_mut(&key) else {
            merged.insert(key, value);
            continue;
        };
        let existing = std::mem::take(slot);
        *slot = match (existing, value) {
            (Value::Array(existing), Value::Array(value))
                if SANDBOX_COMBINED_LISTS.contains(&key_path.as_str()) =>
            {
                Value::Array(combine_sandbox_lists(existing, value))
            }
            (existing @ Value::Object(_), Value::Object(value))
                if !SANDBOX_REPLACED_WHOLE.contains(&key_path.as_str()) =>
            {
                Value::Object(merge_sandbox_block(existing, value, &key_path))
            }
            (_, value) => value,
        };
    }
    merged
}

/// Combines the settings' `sandbox` block with the `sandbox` option, then
/// removes two settings keys that would undo what the option asks for: a
/// `filesystem.disabled: true` when the option configures the filesystem,
/// and the settings' own proxy ports when the option restricts domains.
fn merge_sandbox_settings(base: Value, option: Map<String, Value>) -> Map<String, Value> {
    let configures_filesystem = option.contains_key("filesystem")
        || option
            .get("credentials")
            .and_then(|credentials| credentials.get("files"))
            .and_then(Value::as_array)
            .is_some_and(|files| {
                files
                    .iter()
                    .any(|file| file.get("mode").and_then(Value::as_str) == Some("deny"))
            });
    let sets_disabled = option
        .get("filesystem")
        .and_then(Value::as_object)
        .is_some_and(|filesystem| filesystem.contains_key("disabled"));
    let option_network = option.get("network").and_then(Value::as_object).cloned();

    let mut merged = merge_sandbox_block(base, option, "");

    if configures_filesystem
        && !sets_disabled
        && let Some(Value::Object(filesystem)) = merged.get_mut("filesystem")
        && filesystem.get("disabled") == Some(&Value::Bool(true))
    {
        filesystem.remove_key("disabled");
    }

    if let Some(option_network) = option_network
        && let Some(Value::Object(network)) = merged.get_mut("network")
    {
        let restricts = option_network.contains_key("allowedDomains")
            || option_network
                .get("deniedDomains")
                .and_then(Value::as_array)
                .is_some_and(|denied| !denied.is_empty())
            || option_network.get("strictAllowlist") == Some(&Value::Bool(true));
        if restricts {
            for port in ["httpProxyPort", "socksProxyPort"] {
                if !option_network.contains_key(port) {
                    network.remove_key(port);
                }
            }
        }
    }
    merged
}

fn parse_settings_object(text: &str) -> std::result::Result<Map<String, Value>, String> {
    match serde_json::from_str::<Value>(text) {
        Ok(Value::Object(settings)) => Ok(settings),
        Ok(_) => Err("settings must be a JSON object".to_owned()),
        Err(error) => Err(error.to_string()),
    }
}

fn settings_error(cause: String) -> Error {
    Error::spawn(format!("Failed to load settings: {cause}"))
}

#[cfg(test)]
mod tests {
    use super::{Platform, reject_cmd_metacharacters, validate_skill_name};
    use crate::error::ErrorKind;

    fn config_message(result: crate::error::Result<()>) -> String {
        match result {
            Err(error) if error.kind() == ErrorKind::Config => error.to_string(),
            other => panic!("expected a config error, got {other:?}"),
        }
    }

    #[test]
    fn metacharacters_are_rejected_on_windows_only() {
        for value in [
            "x&calc", "x|whoami", "x<in", "x>out", "x^y", "x%PATH%y", "x!VAR!y", "x\"y", "x\ny",
            "x\ry",
        ] {
            let message = config_message(reject_cmd_metacharacters(
                "resume",
                value,
                Platform::Windows,
            ));
            assert!(message.contains("unsafe"), "{value:?}");
            assert!(message.starts_with("resume value"), "{value:?}");
            assert!(reject_cmd_metacharacters("resume", value, Platform::Unix).is_ok());
        }
    }

    #[test]
    fn rejected_characters_are_listed_sorted_and_once() {
        let message = config_message(reject_cmd_metacharacters(
            "session_id",
            "b|a&c&d|",
            Platform::Windows,
        ));
        assert!(message.ends_with("['&', '|']"), "{message}");
    }

    #[test]
    fn ordinary_title_is_accepted_on_windows() {
        let title = "My project - daily notes (v2) #3";
        assert!(reject_cmd_metacharacters("resume", title, Platform::Windows).is_ok());
    }

    #[test]
    fn skill_name_checks_run_in_the_upstream_order() {
        assert_eq!(
            config_message(validate_skill_name("   ")),
            "Skill names must be non-empty strings"
        );
        assert!(config_message(validate_skill_name(" pdf")).contains("whitespace"));
        assert!(config_message(validate_skill_name("a(b")).contains("parentheses"));
        assert!(config_message(validate_skill_name("*")).contains("Skills::All"));
        assert!(config_message(validate_skill_name("pdf:*")).contains("wildcard-suffix"));
        assert!(config_message(validate_skill_name("/pdf")).contains("start with '/'"));
        assert!(config_message(validate_skill_name("a\\\\b")).contains("consecutive backslashes"));
        assert!(config_message(validate_skill_name("a\\")).contains("unpaired backslash"));
    }
}
