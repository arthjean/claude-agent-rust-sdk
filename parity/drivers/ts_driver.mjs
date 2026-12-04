// TypeScript driver of the differential parity harness.
//
// Usage: node ts_driver.mjs --modules <node_modules> <case.json> --cli <path>
//
// Plays one case of `parity/cases` through the public API of the TypeScript
// Claude Agent SDK (`query`, `tool`, `createSdkMcpServer`,
// `InMemorySessionStore`), with `pathToClaudeCodeExecutable` set to `<path>`,
// the way `parity/drivers/python_driver.py` plays it through the Python SDK.
// `<node_modules>` is the directory `cargo xtask parity-fetch` installs the
// pinned packages into (`target/parity-typescript/node_modules`): the SDK and
// `zod` are imported from there, through the entry point each package
// exports for `import`, the one the SDK itself resolves `zod` to.
//
// Option names of a case are those of the Python `ClaudeAgentOptions`; each is
// mapped to the TypeScript option a TypeScript user would set (see OPTION_MAP
// and buildOptions). An option, step, or value TypeScript has no equivalent
// for exits with status 3 and names it.
//
// The interactive client of Python (`ClaudeSDKClient`) has no class in
// TypeScript: a TypeScript program keeps one `query()` open with an input
// stream it controls. The driver maps the steps onto that:
//
// - connect: `query({prompt: <input stream>, options})`, then awaits
//   `initializationResult()` (Python's connect returns once the initialize
//   request is answered). `{"prompt": "..."}` pushes the same user message
//   Python's connect writes; a list prompt pushes each message.
// - query: pushes the user message Python's `client.query` builds
//   (`type`, `message`, `parent_tool_use_id: null`, `session_id`), since
//   TypeScript has no method that builds it.
// - receive_response: reads `next()` until a result (never `for await`,
//   which would close the query on `break`).
// - interrupt, set_permission_mode, set_model, rewind_files,
//   reconnect_mcp_server, toggle_mcp_server, stop_task, get_mcp_status
//   (`mcpServerStatus()`), get_context_usage (`getContextUsage()`),
//   get_server_info (`initializationResult()`): the Query methods.
// - disconnect: ends the input stream, as a TypeScript program does when it
//   is done, then reads the rest of the stream without journaling it (Python
//   discards it too) until it ends, and calls `close()`.
//
// The journal format is that of parity/README.md, with one difference:
// TypeScript hands the application the CLI's JSON, so a `message` event holds
// the raw message (and `can_use_tool` its raw options object, `call` the raw
// return value), not the canonical `$type` form of the Python classes. The
// harness compares those by presence (parity/README.md, "The TypeScript
// side"). An error is journaled with the kind `ts:<constructor name>`.
//
// Exit status: 0 when the case ran, 1 when it failed, 2 on a usage error, and
// 3 when the case uses something TypeScript cannot express.

import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';

const EXIT_FAILED = 1;
const EXIT_USAGE = 2;
const EXIT_UNSUPPORTED = 3;

class Unsupported extends Error {}
class Failed extends Error {}
class SdkFailure extends Error {
  constructor(error) {
    super(String(error?.message ?? error));
    this.error = error;
  }
}

// Python option name -> TypeScript option name, for values passed as they are.
const OPTION_MAP = {
  tools: 'tools',
  allowed_tools: 'allowedTools',
  disallowed_tools: 'disallowedTools',
  strict_mcp_config: 'strictMcpConfig',
  permission_mode: 'permissionMode',
  continue_conversation: 'continue',
  resume: 'resume',
  session_id: 'sessionId',
  max_turns: 'maxTurns',
  max_budget_usd: 'maxBudgetUsd',
  model: 'model',
  fallback_model: 'fallbackModel',
  betas: 'betas',
  permission_prompt_tool_name: 'permissionPromptToolName',
  cwd: 'cwd',
  settings: 'settings',
  add_dirs: 'additionalDirectories',
  extra_args: 'extraArgs',
  include_partial_messages: 'includePartialMessages',
  include_hook_events: 'includeHookEvents',
  forward_subagent_text: 'forwardSubagentText',
  verbatim_prompts: 'verbatimPrompts',
  fork_session: 'forkSession',
  resume_session_at: 'resumeSessionAt',
  resume_drops_turn: 'resumeDropsTurn',
  setting_sources: 'settingSources',
  skills: 'skills',
  sandbox: 'sandbox',
  plugins: 'plugins',
  max_thinking_tokens: 'maxThinkingTokens',
  effort: 'effort',
  output_format: 'outputFormat',
  enable_file_checkpointing: 'enableFileCheckpointing',
  session_store_flush: 'sessionStoreFlush',
  load_timeout_ms: 'loadTimeoutMs',
  task_budget: 'taskBudget',
  agents: 'agents',
};

// Python options TypeScript has no equivalent for.
const NO_EQUIVALENT = {
  max_buffer_size: 'TypeScript has no option to bound the size of a stdout message',
  user: 'TypeScript has no option to run the CLI as another OS user',
};

const JOURNAL_VARIABLE = 'PARITY_JOURNAL';

/** Returns a JSON-safe copy: undefined, functions, and AbortSignal are dropped. */
function jsonable(value) {
  if (value === undefined || typeof value === 'function' || typeof value === 'symbol') return undefined;
  if (value === null) return null;
  if (typeof value === 'bigint') return Number(value);
  if (typeof value !== 'object') return value;
  if (typeof AbortSignal !== 'undefined' && value instanceof AbortSignal) return undefined;
  if (value instanceof Error) return { $type: 'Error', name: value.name, message: value.message };
  if (Array.isArray(value)) return value.map((item) => { const j = jsonable(item); return j === undefined ? null : j; });
  const out = {};
  for (const [key, item] of Object.entries(value)) {
    const j = jsonable(item);
    if (j !== undefined) out[key] = j;
  }
  return out;
}

function journal(event, fields) {
  const path = process.env[JOURNAL_VARIABLE];
  if (!path) return;
  const record = {};
  for (const [key, value] of Object.entries(fields)) {
    const j = jsonable(value);
    record[key] = j === undefined ? null : j;
  }
  record.event = event;
  fs.appendFileSync(path, JSON.stringify(record) + '\n');
}

function errorRecord(error) {
  const name = error?.constructor?.name ?? error?.name ?? typeof error;
  return {
    kind: `ts:${name}`,
    exit_code: typeof error?.exitCode === 'number' ? error.exitCode : null,
    message: String(error?.message ?? error),
  };
}

let STORE_APPENDS = null;

function canUseTool(decision) {
  const behavior = decision?.behavior;
  const updates = decision?.updated_permissions;
  if (behavior === 'allow') {
    if (!(updates === undefined || updates === null || updates === 'suggestions' || Array.isArray(updates))) {
      throw new Failed(`option can_use_tool has an unexpected value: ${JSON.stringify(decision)}`);
    }
  } else if (behavior !== 'deny' && behavior !== 'wait') {
    throw new Failed(`option can_use_tool has an unexpected value: ${JSON.stringify(decision)}`);
  }
  return async (toolName, input, options) => {
    journal('can_use_tool', { tool_name: toolName, input, context: options });
    if (behavior === 'allow') {
      const result = { behavior: 'allow' };
      if (decision.updated_input !== undefined && decision.updated_input !== null) result.updatedInput = decision.updated_input;
      if (updates === 'suggestions') {
        if (options?.suggestions !== undefined) result.updatedPermissions = options.suggestions;
      } else if (Array.isArray(updates)) {
        result.updatedPermissions = updates;
      }
      return result;
    }
    if (behavior === 'deny') {
      return { behavior: 'deny', message: decision.message ?? '', interrupt: decision.interrupt ?? false };
    }
    return new Promise(() => {});
  };
}

function hookCallback(name, output) {
  return async (input, toolUseID, options) => {
    journal('hook', { callback: name, input, tool_use_id: toolUseID ?? null, context: options });
    return output;
  };
}

function hooks(events) {
  const built = {};
  for (const [event, matchers] of Object.entries(events)) {
    built[event] = matchers.map((matcher, index) => {
      const entry = {
        hooks: (matcher.hooks ?? []).map((output, position) => hookCallback(`${event}/${index}/${position}`, output)),
      };
      if (matcher.matcher !== undefined && matcher.matcher !== null) entry.matcher = matcher.matcher;
      if (matcher.timeout !== undefined && matcher.timeout !== null) entry.timeout = matcher.timeout;
      if (matcher.on_failure !== undefined && matcher.on_failure !== null) entry.onFailure = matcher.on_failure;
      return entry;
    });
  }
  return built;
}

function toolContent(block) {
  if (!['text', 'image', 'resource_link', 'resource'].includes(block?.type)) {
    throw new Unsupported(`tool content type ${block?.type ?? '(none)'}`);
  }
  return block;
}

async function sdkServer(sdk, z, name, config) {
  const tools = [];
  for (const definition of config.tools ?? []) {
    const result = definition.result ?? {};
    const response = {
      content: (result.content ?? []).map(toolContent),
      isError: result.is_error ?? false,
    };
    const handler = async (args) => {
      journal('tool', { server: name, tool: definition.name, arguments: args });
      if ('raise' in definition) throw new Error(definition.raise);
      if (definition.wait) await new Promise(() => {});
      return response;
    };
    // TypeScript takes a Zod schema, not JSON Schema: a TypeScript user who
    // holds a JSON Schema converts it with Zod's own `fromJSONSchema`.
    let schema;
    try {
      schema = z.fromJSONSchema(definition.input_schema);
    } catch (error) {
      throw new Unsupported(`value input_schema of tool ${definition.name}: zod cannot read it (${error.message})`);
    }
    const extras = {};
    if (definition.annotations !== undefined && definition.annotations !== null) extras.annotations = definition.annotations;
    tools.push(sdk.tool(definition.name, definition.description ?? '', schema, handler, extras));
  }
  return sdk.createSdkMcpServer({ name, version: config.version ?? '1.0.0', tools });
}

async function mcpServers(sdk, z, value) {
  if (typeof value === 'string') {
    throw new Unsupported('value mcp_servers as a string (JSON text or a file path): TypeScript mcpServers takes only an object');
  }
  const servers = {};
  for (const [name, config] of Object.entries(value)) {
    const type = config.type ?? 'stdio';
    if (type === 'sdk') servers[name] = await sdkServer(sdk, z, name, config);
    else if (['stdio', 'sse', 'http'].includes(type)) servers[name] = config;
    else throw new Unsupported(`mcp server type ${type}`);
  }
  return servers;
}

function systemPrompt(value) {
  if (value === null || typeof value === 'string') return value;
  if (typeof value === 'object') {
    if (value.type === 'preset') {
      const out = { type: 'preset', preset: value.preset };
      if ('append' in value) out.append = value.append;
      if ('exclude_dynamic_sections' in value) out.excludeDynamicSections = value.exclude_dynamic_sections;
      if ('snapshot' in value) out.snapshot = value.snapshot;
      return out;
    }
    if (value.type === 'custom') {
      const out = { type: 'custom', prompt: value.prompt };
      if ('snapshot' in value) out.snapshot = value.snapshot;
      return out;
    }
    throw new Unsupported(`value system_prompt of type ${value.type}: TypeScript systemPrompt has no ${value.type} form`);
  }
  throw new Failed('system_prompt has an unexpected value');
}

function thinking(value) {
  if (value === null || typeof value !== 'object') return value;
  const out = {};
  for (const [key, item] of Object.entries(value)) {
    if (key === 'type' || key === 'display') out[key] = item;
    else if (key === 'budget_tokens') out.budgetTokens = item;
    else throw new Unsupported(`value thinking.${key}`);
  }
  return out;
}

class JournaledStoreFactory {
  static make(sdk) {
    class JournaledStore extends sdk.InMemorySessionStore {
      async append(key, entries) {
        journal('store_append', { key, entries });
        await super.append(key, entries);
        STORE_APPENDS += 1;
      }
    }
    STORE_APPENDS = 0;
    return new JournaledStore();
  }
}

async function buildOptions(sdk, z, caseValue, cli) {
  const options = { pathToClaudeCodeExecutable: cli };
  const given = caseValue.options ?? {};
  // TypeScript replaces the inherited environment when `env` is set; its docs
  // tell a program to spread `process.env` to keep it, which is what Python's
  // `env` means (merged over the inherited environment).
  let env = null;
  for (const [name, value] of Object.entries(given)) {
    if (name in NO_EQUIVALENT) throw new Unsupported(`option ${name}: ${NO_EQUIVALENT[name]}`);
    if (name in OPTION_MAP) {
      options[OPTION_MAP[name]] = value;
    } else if (name === 'system_prompt') {
      const prompt = systemPrompt(value);
      if (prompt !== null) options.systemPrompt = prompt;
    } else if (name === 'thinking') {
      options.thinking = thinking(value);
    } else if (name === 'env') {
      env = { ...(env ?? {}), ...value };
    } else if (name === 'client_app') {
      // The TypeScript docs name CLAUDE_AGENT_SDK_CLIENT_APP in `env` as the way.
      env = { ...(env ?? {}), CLAUDE_AGENT_SDK_CLIENT_APP: value };
    } else if (name === 'mcp_servers') {
      options.mcpServers = await mcpServers(sdk, z, value);
    } else if (name === 'can_use_tool') {
      options.canUseTool = canUseTool(value);
    } else if (name === 'hooks') {
      options.hooks = hooks(value);
    } else if (name === 'stderr') {
      if (value) options.stderr = (data) => journal('stderr', { line: data });
    } else if (name === 'session_store') {
      if (value !== 'memory') throw new Failed(`option session_store has an unexpected value: ${value}`);
      options.sessionStore = JournaledStoreFactory.make(sdk);
    } else {
      throw new Unsupported(`option ${name}`);
    }
  }
  if (env !== null) options.env = { ...process.env, ...env };
  const delivery = caseValue.mcp_servers_delivery ?? 'argv';
  if (delivery !== 'argv' && delivery !== 'initialize') {
    throw new Failed(`unknown mcp_servers_delivery ${JSON.stringify(delivery)}`);
  }
  options.mcpServersDelivery = delivery;
  return options;
}

/** An input stream the driver feeds and ends. */
class Input {
  constructor() {
    this.queue = [];
    this.wake = null;
    this.ended = false;
  }
  push(message) {
    this.queue.push(message);
    this.wake?.();
  }
  end() {
    this.ended = true;
    this.wake?.();
  }
  async *[Symbol.asyncIterator]() {
    for (;;) {
      if (this.queue.length > 0) {
        yield this.queue.shift();
        continue;
      }
      if (this.ended) return;
      await new Promise((resolve) => { this.wake = resolve; });
      this.wake = null;
    }
  }
}

function promptValue(value) {
  if (typeof value === 'string') return value;
  if (Array.isArray(value)) {
    return (async function* messages() {
      for (const message of value) yield message;
    })();
  }
  throw new Failed('a prompt must be a string or a list of messages');
}

function userMessage(prompt, sessionId) {
  return { type: 'user', message: { role: 'user', content: prompt }, parent_tool_use_id: null, session_id: sessionId };
}

async function readUntilResult(q, what) {
  let result = false;
  try {
    for (;;) {
      const next = await q.next();
      if (next.done) break;
      const message = next.value;
      const isResult = message?.type === 'result';
      journal('message', { message, store_appends: isResult && STORE_APPENDS !== null ? STORE_APPENDS : null });
      if (isResult) {
        result = true;
        return;
      }
    }
  } catch (error) {
    throw new SdkFailure(error);
  }
  if (!result) throw new Failed(`${what} held no result`);
}

function journalCall(step, method, outcome, expectError) {
  if (outcome instanceof SdkFailure) {
    journal('call', { step, method, error: errorRecord(outcome.error) });
    if (!expectError) throw new Failed(`${outcome.error?.constructor?.name}: ${outcome.error?.message ?? outcome.error}`);
    return false;
  }
  journal('call', { step, method, result: outcome ?? null });
  return true;
}

async function oneShot(sdk, caseValue, options, expectError) {
  let outcome = null;
  try {
    const q = sdk.query({ prompt: promptValue(caseValue.prompt), options });
    let result = false;
    try {
      for await (const message of q) {
        const isResult = message?.type === 'result';
        journal('message', { message, store_appends: isResult && STORE_APPENDS !== null ? STORE_APPENDS : null });
        result = result || isResult;
      }
    } catch (error) {
      throw new SdkFailure(error);
    }
    if (!result) throw new Failed('the stream held no result');
  } catch (error) {
    if (error instanceof SdkFailure) outcome = error;
    else throw error;
  }
  journalCall(null, 'query', outcome, expectError);
}

class Client {
  constructor(sdk, options) {
    this.sdk = sdk;
    this.options = options;
    this.q = null;
    this.input = null;
  }
  need() {
    if (!this.q) throw new SdkFailure(new Error('Not connected'));
    return this.q;
  }
  async connect(argument) {
    this.input = new Input();
    this.q = this.sdk.query({ prompt: this.input, options: this.options });
    if (argument && typeof argument === 'object' && 'prompt' in argument) {
      const prompt = argument.prompt;
      if (typeof prompt === 'string') this.input.push(userMessage(prompt, 'default'));
      else if (Array.isArray(prompt)) for (const message of prompt) this.input.push(message);
      else throw new Failed('a prompt must be a string or a list of messages');
    }
    await this.q.initializationResult();
    return null;
  }
  async query(argument) {
    this.need();
    const sessionId = 'session_id' in argument ? argument.session_id : 'default';
    const prompt = argument.prompt;
    if (typeof prompt === 'string') this.input.push(userMessage(prompt, sessionId));
    else if (Array.isArray(prompt)) {
      for (const message of prompt) this.input.push('session_id' in message ? message : { ...message, session_id: sessionId });
    } else throw new Failed('a prompt must be a string or a list of messages');
    return null;
  }
  async disconnect() {
    if (!this.q) return null;
    const q = this.q;
    this.input.end();
    const drained = (async () => {
      try {
        for (;;) {
          const next = await q.next();
          if (next.done) return;
        }
      } catch {
        // An error after the end of the input is not part of the case.
      }
    })();
    const timer = new Promise((resolve) => setTimeout(resolve, 5000));
    await Promise.race([drained, timer]);
    q.close();
    this.q = null;
    return null;
  }
}

async function play(client, action, argument) {
  switch (action) {
    case 'connect':
      return client.connect(argument);
    case 'query':
      return client.query(argument);
    case 'receive_response':
      await readUntilResult(client.need(), 'the response');
      return null;
    case 'interrupt':
      return client.need().interrupt();
    case 'set_permission_mode':
      return client.need().setPermissionMode(argument);
    case 'set_model':
      return client.need().setModel(argument ?? undefined);
    case 'rewind_files':
      return client.need().rewindFiles(argument);
    case 'reconnect_mcp_server':
      return client.need().reconnectMcpServer(argument);
    case 'toggle_mcp_server':
      return client.need().toggleMcpServer(argument.name ?? '', argument.enabled ?? true);
    case 'stop_task':
      return client.need().stopTask(argument);
    case 'get_mcp_status':
      return client.need().mcpServerStatus();
    case 'get_context_usage':
      return client.need().getContextUsage();
    case 'get_server_info':
      return client.need().initializationResult();
    case 'disconnect':
      return client.disconnect();
    default:
      throw new Unsupported(`step ${action}`);
  }
}

async function clientSteps(sdk, steps, options, expectError) {
  const client = new Client(sdk, options);
  for (let index = 0; index < steps.length; index += 1) {
    const step = steps[index];
    const entries = step && typeof step === 'object' ? Object.entries(step) : [];
    if (entries.length !== 1) throw new Failed(`step ${index} must hold exactly one action`);
    const [action, argument] = entries[0];
    let outcome;
    try {
      outcome = await play(client, action, argument);
    } catch (error) {
      if (error instanceof Unsupported || error instanceof Failed) throw error;
      outcome = error instanceof SdkFailure ? error : new SdkFailure(error);
    }
    let goOn;
    try {
      goOn = journalCall(index, action, outcome, expectError);
    } catch (error) {
      if (error instanceof Failed) throw new Failed(`step ${index} (${action}): ${error.message}`);
      throw error;
    }
    if (!goOn) {
      try {
        await client.disconnect();
      } catch {
        // Ignored, as the Python driver does.
      }
      break;
    }
  }
}

/**
 * The file a bare `import` of `name` loads from `modules`: the target of the
 * package's `exports["."]` for the conditions `node`, `import` and `default`,
 * in the order the package lists them, or its `module` or `main` entry.
 */
function entryPoint(modules, name) {
  const directory = path.join(modules, ...name.split('/'));
  const manifest = JSON.parse(fs.readFileSync(path.join(directory, 'package.json'), 'utf8'));
  let target = manifest.exports;
  if (target && typeof target === 'object' && !Array.isArray(target) && '.' in target) target = target['.'];
  while (target && typeof target === 'object' && !Array.isArray(target)) {
    const condition = Object.keys(target).find((key) => ['node', 'import', 'default'].includes(key));
    if (condition === undefined) {
      target = undefined;
      break;
    }
    target = target[condition];
  }
  if (typeof target !== 'string') target = manifest.module ?? manifest.main ?? 'index.js';
  return pathToFileURL(path.join(directory, target)).href;
}

async function main() {
  const argv = process.argv.slice(2);
  if (argv.length !== 5 || argv[0] !== '--modules' || argv[3] !== '--cli') {
    process.stderr.write('usage: ts_driver.mjs --modules <node_modules> <case.json> --cli <path>\n');
    return EXIT_USAGE;
  }
  const [, modules, casePath, , cli] = argv;
  let caseValue;
  try {
    caseValue = JSON.parse(fs.readFileSync(casePath, 'utf8'));
  } catch (error) {
    process.stderr.write(`ts-driver: cannot read the case: ${error.message}\n`);
    return EXIT_USAGE;
  }
  if (caseValue === null || typeof caseValue !== 'object' || Array.isArray(caseValue)) {
    process.stderr.write('ts-driver: a case must be a JSON object\n');
    return EXIT_USAGE;
  }
  let sdk;
  let z;
  try {
    sdk = await import(entryPoint(modules, '@anthropic-ai/claude-agent-sdk'));
    z = await import(entryPoint(modules, 'zod'));
  } catch (error) {
    process.stderr.write(`ts-driver: cannot import the SDK from ${modules} (run cargo xtask parity-fetch): ${error.message}\n`);
    return EXIT_USAGE;
  }
  try {
    const options = await buildOptions(sdk, z, caseValue, cli);
    const expectError = caseValue.expect_error === true;
    if (caseValue.steps === undefined) await oneShot(sdk, caseValue, options, expectError);
    else await clientSteps(sdk, caseValue.steps, options, expectError);
  } catch (error) {
    if (error instanceof Unsupported) {
      process.stderr.write(`ts-driver: unsupported ${error.message}\n`);
      return EXIT_UNSUPPORTED;
    }
    process.stderr.write(`ts-driver: ${error?.constructor?.name}: ${error?.message ?? error}\n`);
    return EXIT_FAILED;
  }
  return 0;
}

const code = await main();
// The SDK may leave timers or a child behind; exit once the journal is written.
process.exit(code);
