# Agent hook adapters

AI Agent Guardrails has seven native adapter IDs: `claude`, `codex`, `hermes`, `gemini`,
`cursor`, `copilot`, and `cowork`.

## Easiest: `aiguard init`

```sh
aiguard init                  # every detected client; shows a plan and asks first
aiguard init --agent claude   # just one (repeat or comma-separate for several)
aiguard init --dry-run        # preview only; writes nothing
aiguard uninstall             # remove aiguard's hooks and turn collection off
```

`init` edits the settings of Claude Code, Codex, Gemini CLI, Cursor and Copilot CLI.
It is built and CI-checked for Windows, macOS and Linux against throwaway home
folders. Claude Code 2.1.333 on macOS was checked loading and enforcing the hooks
`init` wrote; other clients and operating systems are not yet verified (see
[verification](verification.md)). It copies the executable and engine to
`~/.aiguard/bin`, writes the default rules to `~/.aiguard/rules.yaml`
(never overwriting your edits), and turns collection on with the log at
`~/.aiguard/events.jsonl`. Then it merges the hooks into the client's settings:

| Client | File `init` edits |
| --- | --- |
| Claude Code | `~/.claude/settings.json` |
| Codex | `~/.codex/hooks.json` |
| Gemini CLI | `~/.gemini/settings.json` |
| Cursor | `~/.cursor/hooks.json` |
| Copilot CLI | `~/.copilot/hooks/aiguard.json` (a aiguard-named file in Copilot's hooks folder; `COPILOT_HOME` is honored) |

Safety rules: only entries whose command is the `aiguard` executable running
`hook --agent <client>` are ever replaced or removed; your other settings and
hooks stay. Running `init` again makes no changes to settings files. Every changed
file is backed up beside the original as `*.aiguard-<timestamp>.bak` (earlier
backups are never overwritten) and written atomically. A settings file that is not
plain JSON (for example, one with comments) is never rewritten: `init` then stops
before changing anything, and you can skip that client with `--agent` or merge by
hand. `uninstall` skips such a file, removes the rest, and leaves collection on.
An edited file is re-written as standard JSON, so key order, indentation and a
byte-order mark may change; the backup keeps the original. `init` never approves
trust prompts, so you still restart the client and approve its hooks.

`init` uses the default client folders (only Copilot's `COPILOT_HOME` is honored).
If you moved a client's configuration folder, or want a project-level settings
file, use [manual setup](manual-setup.md). The global `--state` option is not used
by `init`; it keeps its state in `~/.aiguard/state`. `--home DIR` treats DIR as
the home folder, which is useful for trying `init` on a copy.

`uninstall` removes aiguard's hooks from the clients above and, when run without
`--agent`, turns collection off. It does not touch hooks you added by hand (Hermes,
Cowork, project files); those stay inert while collection is off. Your events and
rules are kept; delete only `events.jsonl` and `rules.yaml` if you want them gone,
and leave `bin/` and `state/` in place while any aiguard hook remains, because a
hook whose executable is missing can deny tool calls.

Hermes (YAML) and Cowork (a plugin) are not edited by `init`; follow their
sections below. `init` cannot confirm that a client actually calls the hook, so
test an allowed action and a harmless blocked one.

## By hand

To review everything before it is applied, use `config --agent ID` to print the
hooks, then merge the `hooks` entries into your configuration yourself (see
[manual setup](manual-setup.md)). `config` does not edit agent files, enable hooks,
approve trust, or start an agent. Preserve existing entries when merging.
Restart/reload the agent as its own documentation requires.

Each configured event invokes the absolute AI Agent Guardrails executable and state path
with `hook --agent AGENT --event EVENT`. The explicit event lets the host emit a
native denial for a known pre-tool event even if stdin is malformed. If the
payload supplies `hook_event_name`, it must match `--event` exactly, except the
documented Copilot `notification` callback's `Notification` discriminator. Unknown
agents, unregistered events, and mismatches are errors. Native command hooks
send one JSON object on stdin; stdout contains only a vendor response object.

A successful policy check normally returns `{}`. Cursor `preToolUse` and the
observational `subagentStart` instead receive documented `{"permission":"allow"}` responses,
including when aiguard is stopped. These responses continue through the hook while
leaving the agent's own permission checks in control. A policy denial uses the
vendor's documented response shape.
Only the preventive events listed below are enforceable in the current source.
Other rule matches are recorded as `would_block`; completed actions are never
undone, and stop events never force an agent into another turn.

v0.3.1 packages include all seven adapters. Installed Cursor and Cowork results
are scoped to the versions and execution hosts below. Copilot CLI also passed
Windows installed-client checks with v0.3.1. Historical v0.2.0 downloads contain only Claude
Code, Codex, Hermes, and Gemini CLI; v0.1.0 contains the original three adapters.
Antigravity is not supported yet (see [Antigravity](#antigravity)).

Native hooks can request blocking at the specific preventive events below.
The separate [OTLP and provider audit sources](telemetry-sources.md) are always
observation-only and never evaluate block rules. `--agent copilot` is not
`--source copilot-otel`, `copilot-audit`, or `copilot-session`; the same separation
applies to Cursor and Cowork.

## Claude Code

Merge the snippet into the `hooks` object in `.claude/settings.json` or your
user settings. AI Agent Guardrails uses synchronous command hooks and subscribes to all
tool names by omitting a matcher. Existing agent permission and trust settings
still apply. The generated command uses your selected host shell; on Windows
use `config --agent claude --shell powershell`. The adapter explicitly emits
`"shell": "powershell"` for the host's PowerShell `&` command, and `"shell":
"bash"` for a POSIX command. This matters because Claude normally uses Git Bash
on Windows when it is installed, falling back to PowerShell only when it is not.
The explicit field keeps the selected command dialect and hook shell aligned.
Claude also supports shell-free exec form through `type: "command"` plus
`command: EXE` and `args: [...]`; there is no separate `type: "exec"`. The
current engine config API accepts a command string and therefore emits shell
form. The exact generated command must work in the specified shell.

Preventive events:

| Event | Native denial on stdout |
| --- | --- |
| `PreToolUse` | `{"hookSpecificOutput":{"hookEventName":"PreToolUse","permissionDecision":"deny","permissionDecisionReason":"Blocked by AI Agent Guardrails policy"}}` |
| `PermissionRequest` | `{"hookSpecificOutput":{"hookEventName":"PermissionRequest","decision":{"behavior":"deny","message":"Blocked by AI Agent Guardrails policy"}}}` |

`PermissionRequest` runs only when the agent requests approval; it is not a
replacement for `PreToolUse`. AI Agent Guardrails does not auto-approve either event.

The explicit registry has 27 events:

| Phase | Events |
| --- | --- |
| pre | `UserPromptSubmit`, `PreToolUse`, `PermissionRequest`, `PreCompact`, `Elicitation` |
| post | `PostToolUse`, `PostToolUseFailure`, `PostToolBatch`, `PermissionDenied`, `PostCompact`, `ElicitationResult` |
| lifecycle | `SessionStart`, `Setup`, `InstructionsLoaded`, `Notification`, `SubagentStart`, `SubagentStop`, `TaskCreated`, `TaskCompleted`, `Stop`, `StopFailure`, `TeammateIdle`, `ConfigChange`, `CwdChanged`, `DirectoryAdded`, `FileChanged`, `SessionEnd` |

`WorktreeCreate` and `WorktreeRemove` are deliberately excluded: these replace
native worktree operations. `PreModelSwitch`, `PostModelSwitch`,
`UserPromptExpansion`, and `MessageDisplay` are outside this release. An event
being supported upstream does not imply AI Agent Guardrails subscribes to it.

Source: [official Claude hook reference](https://code.claude.com/docs/en/hooks),
including [exec and shell form](https://code.claude.com/docs/en/hooks#exec-form-and-shell-form),
[command hook fields](https://code.claude.com/docs/en/hooks#command-hook-fields), [PreToolUse](https://code.claude.com/docs/en/hooks#pretooluse-decision-control)
and [PermissionRequest](https://code.claude.com/docs/en/hooks#permissionrequest-decision-control),
read 2026-10-28.

## Codex

Merge the generated snippet into `.codex/hooks.json` or `~/.codex/hooks.json`.
Codex also supports inline hooks in `config.toml`; the generated output uses the
native JSON form. User, project, managed, and plugin hook sources can all
contribute matching hooks.

> **Trust is required, and skipping it is silent.** Codex runs a non-managed hook
> only after you review and trust its exact definition. Until then it skips the
> hook without any warning, so aiguard sees nothing and blocks nothing. After
> `aiguard init`, run `codex`, type `/hooks`, and trust the aiguard entries (Codex
> lists them as "Unnamed hook", because its hook format has no name field; check
> the command shows `aiguard ... hook --agent codex`). Changed definitions need a
> new review. aiguard never changes trust settings. Verified on Windows 11 with
> Codex 0.174.0: before trust, 0 events and `.env` written; after trust, `.env`
> blocked.

Codex uses the same `PreToolUse` and `PermissionRequest` denial JSON shown above.
Shell and unified exec tools appear as `Bash`; patch edits appear as
`apply_patch`, with the patch text in `tool_input.command`. Since v0.4.2, path rules
also see the patch's declared targets (`*** Add File:`, `*** Update File:`,
`*** Delete File:` and `*** Move to:` lines), so `protect-env-files` blocks a Codex
patch that creates or edits `.env`. Earlier versions saw no path for these patches. MCP and other local function tools
use their own names and JSON arguments. Tool-specific coverage has upstream
exceptions; use the official tool coverage table for your client/version.
The legacy `notify`/`agent-turn-complete` surface is not this hook protocol.

The explicit registry has 12 events:

| Phase | Events |
| --- | --- |
| pre | `PreToolUse`, `PermissionRequest`, `PreCompact`, `UserPromptSubmit` |
| post | `PostToolUse`, `PostCompact` |
| lifecycle | `SessionStart`, `SessionEnd`, `SubagentStart`, `SubagentStop`, `Stop`, `Interrupt` |

Only `PreToolUse` and `PermissionRequest` are preventive here. `PostToolUse`
never reverses a tool. `Stop`/`SubagentStop` responses are `{}` to avoid unwanted
continuation. `SessionEnd` and `Interrupt` have a three-second timeout because
Codex caps them at three seconds; other commands use ten seconds. A busy state
lock or unavailable dependency can exceed those windows, so delivery is not
guaranteed.

Source: [official Codex hooks](https://learn.chatgpt.com/docs/hooks), especially
[tool coverage](https://learn.chatgpt.com/docs/hooks#tool-coverage) and
[PreToolUse](https://learn.chatgpt.com/docs/hooks#pretooluse), read 2026-10-28.
These command hooks target supported local Codex execution. Cloud orchestration
can have different managed MCP hook requirements.

## Hermes Agent

Current Hermes supports native shell hooks in profile `config.yaml`, plus
Python plugin callbacks. AI Agent Guardrails uses native shell hooks, so no Python bridge
or custom plugin is necessary. JSON objects are valid YAML: merge the generated
`hooks` mapping into the profile's existing configuration. Example:

```yaml
hooks:
  pre_tool_call:
    - command: "'/absolute/path/aiguard' --state '/absolute/state' hook --agent hermes --event pre_tool_call"
      timeout: 10
      fail_closed: true
  post_tool_call:
    - command: "'/absolute/path/aiguard' --state '/absolute/state' hook --agent hermes --event post_tool_call"
      timeout: 10
```

Hermes splits a command into argv and launches a subprocess without a shell.
On POSIX this uses `shlex.split`; current Windows source uses Hermes's
`split_command_line` compatibility helper to preserve path backslashes. Do not
use PowerShell's `&` call operator, shell expansion, or shell pipelines in a
Hermes command. The host must render a native argv-compatible command even when
`--shell powershell` is selected. On Windows, wrap each executable/state path
in simple double quotes and preserve backslashes, including a final backslash.
Windows filenames cannot contain literal double quotes. POSIX apostrophe
escaping does not roundtrip through Hermes's Windows tokenizer, and Windows
`list2cmdline` escaping is also unsuitable for this intermediate command string:
the tokenizer does not undo its escaped backslashes before quotes. After the
native tokenizer produces argv, Python's subprocess layer handles Windows
process serialization itself. Review the final command on the actual platform.
The adapter rejects the PowerShell call operator to make a bad configuration
observable.

Hermes requires consent for each `(event, command)` pair. Unapproved hooks can
be skipped, and safe mode can disable hook callbacks. AI Agent Guardrails does not grant
consent, install plugins, alter `hooks_auto_accept`, or change safe mode.

The shell stdin envelope contains `hook_event_name`, `tool_name`, `tool_input`,
`session_id`, `cwd`, `profile`, and `extra`. Native `args` becomes `tool_input`;
event-specific kwargs such as `result`, `user_message`, `task_id`, and
`tool_call_id` appear in `extra`. `tool_input` is null for non-tool events.
AI Agent Guardrails also accepts documented Python callback `args` when replaying a
payload with an explicit event. It never substitutes `task_id` for `session_id`.

Only `pre_tool_call` is preventive. It runs synchronously before tool dispatch.
AI Agent Guardrails returns `{"action":"block","message":"Blocked by AI Agent Guardrails policy"}`
to veto execution and `{}` to leave native processing in control. Upstream's
`_get_pre_tool_call_directive_details` recognizes a block only with a nonempty
message. The native shell parser translates this JSON into the plugin callback's
block directive. `fail_closed: true` requests upstream denial on subprocess
failure, timeout, nonzero exit without a directive, or malformed output.
The host also emits the canonical denial for recognized pre-tool failures.

The explicit registry has 22 events:

| Phase | Events |
| --- | --- |
| pre | `pre_tool_call`, `pre_llm_call`, `pre_api_request`, `pre_auxiliary_call`, `pre_approval_request`, `on_human_input_request` |
| post | `post_tool_call`, `post_llm_call`, `post_api_request`, `api_request_error`, `post_auxiliary_call`, `post_compaction`, `post_approval_response`, `on_human_input_resolved` |
| lifecycle | `on_session_start`, `on_session_end`, `on_session_finalize`, `on_session_reset`, `on_session_delete`, `subagent_start`, `subagent_stop`, `agent_loop_stopped` |

This excludes transform, streaming, gateway dispatch, verification, and unrelated
plugin hook families. Gateway `HOOK.yaml`/`handler.py` notification hooks are a
separate asynchronous surface and cannot provide this preventive guarantee.
Older Hermes versions lacking native shell hooks or `fail_closed` need a
separately reviewed integration; do not assume this snippet is compatible.

Sources, read 2026-10-28:

- [Official Hermes Event Hooks](https://hermes-agent.nousresearch.com/docs/user-guide/features/hooks/)
- [Official observer contract](https://hermes-agent.nousresearch.com/docs/developer-guide/observer-hooks/)
- [Pinned shell-hook implementation](https://github.com/NousResearch/hermes-agent/blob/0c74cc682dc81bf78b78a1737b3ee77a820ccb79/agent/shell_hooks.py)
- [Pinned plugin dispatch](https://github.com/NousResearch/hermes-agent/blob/0c74cc682dc81bf78b78a1737b3ee77a820ccb79/hermes_cli/plugins.py)
- [Pinned Windows argv helper](https://github.com/NousResearch/hermes-agent/blob/0c74cc682dc81bf78b78a1737b3ee77a820ccb79/hermes_cli/_subprocess_compat.py)

## Gemini CLI

Gemini CLI is the fourth adapter, available in v0.2.0. Extract the matching
package and keep the executable beside its engine library. This integration is
for Gemini CLI only, not Antigravity.

> **Sign-in change.** Since June 18, 2026, Google no longer serves Gemini CLI for
> personal "Sign in with Google" accounts (Code Assist for individuals, AI Pro and
> AI Ultra); sign-in fails with "This client is no longer supported". Gemini CLI
> still works with a paid Gemini API key or Vertex AI, and aiguard's hooks are the
> same either way. Google directs personal accounts to Antigravity (below).

From the extracted package directory, start a state directory and print the
configuration for review:

```sh
./aiguard --state "$PWD/aiguard-state" start \
  --output "$PWD/events.jsonl" --rules "$PWD/examples/rules/default.yaml"
./aiguard --state "$PWD/aiguard-state" config --agent gemini
```

On Windows, use PowerShell:

```powershell
$guardState = Join-Path $PWD 'aiguard-state'
$guardOutput = Join-Path $PWD 'events.jsonl'
$guardRules = Join-Path $PWD 'examples\rules\default.yaml'
.\aiguard.exe --state $guardState start --output $guardOutput --rules $guardRules
.\aiguard.exe --state $guardState config --agent gemini
```

Review the printed JSON and merge its `hooks` entries into user
`~/.gemini/settings.json` or a trusted project's `.gemini/settings.json`.
Preserve existing settings and hooks; do not overwrite the whole file with the
snippet. Each event contains a hook-definition array with a nested `hooks` array
of `type: "command"` entries. Generated timeouts are `10000` **milliseconds**
(ten seconds), not seconds. Tool hooks match all tool names.

The inspected Gemini runtime shell helper selects PowerShell on Windows and
`bash -c` on Unix in npm `@google/gemini-cli` 0.66.0 source
(`970413207732f5d4d8c50540c7fc359c44fdaaf2`). The helper prefers `pwsh.exe` on Windows and
falls back to `powershell.exe`. This describes runtime components, not a verified
whole-client integration. AI Agent Guardrails renders the matching command dialect
independently of `--shell`; do not replace the Windows PowerShell call operator
with Hermes argv quoting. Unix commands use POSIX-compatible quoting.

Gemini substitutes five literal macros even inside quoted hook commands. To
avoid changing executable or state paths during dispatch, `config --agent gemini`
rejects either path when it contains `$GEMINI_PROJECT_DIR`, `$GEMINI_CWD`,
`$GEMINI_PLANS_DIR`, `$GEMINI_SESSION_ID`, or `$CLAUDE_PROJECT_DIR`. Choose
different executable and state paths; adding shell quotes does not prevent
this upstream substitution.

Open Gemini CLI in the intended workspace and review the definitions through
`/hooks panel`. Follow its normal project-hook review and any workspace trust
prompts; changed project hooks may require review again. Native hook enablement,
permissions, and trust still apply. AI Agent Guardrails does not install Gemini, edit its
settings, grant trust, or bypass consent. A printed configuration and aiguard
`status` output do not establish that the client invokes the hooks.

The explicit registry has nine events:

| Phase | Events | AI Agent Guardrails enforcement |
| --- | --- | --- |
| pre | `BeforeTool` | Native tool denial |
| pre | `BeforeAgent`, `BeforeToolSelection`, `PreCompress` | Observe only |
| post | `AfterTool`, `AfterAgent` | Observe only |
| lifecycle | `SessionStart`, `SessionEnd`, `Notification` | Observe only |

`SessionEnd` delivery is best effort: upstream shutdown does not wait for the
hook to finish, so its callback can be lost. The configured nine-event inventory
is not a guarantee that every event will be observed in a live session.

Only `BeforeTool` is enforceable in AI Agent Guardrails. A matching block rule returns:

```json
{"decision":"deny","reason":"Blocked by AI Agent Guardrails policy"}
```

A successful check returns `{}` and leaves native permissions in control; it
never auto-approves a tool. For a recognized `BeforeTool` invocation, the host
also returns a native denial on handled input, rule, or engine-output failures.
This does not guarantee denial if the client skips a hook, cannot launch it,
or times it out.

Other registered events return `{}` even for block matches, which are recorded
as `would_block`. AI Agent Guardrails does not hide completed tool results, rewrite tool
inputs, reject responses, force another turn, or filter tool selection. Upstream
flow-control capabilities on other events do not expand this adapter's contract.
`BeforeModel` and `AfterModel` are deliberately excluded to avoid model-request
and response-chunk overhead.

Native `tool_name` values include `read_file`, `write_file`, `replace`, and
`run_shell_command`; their arguments arrive in `tool_input`. The current rules
include these names and the `gemini` selector. Configuration-integrity examples
include `.gemini/settings.json`, `.gemini/hooks/`, and `GEMINI.md`. Direct path
rules cover the native `file_path` arguments of `read_file`, `write_file`, and
`replace`. They do not interpret `read_many_files` include globs or expand them
into file paths; do not assume the direct-file policy covers that tool.

Gemini MCP tool names use single separators, such as `mcp_fetch_fetch` and
`mcp_playwright_browser_evaluate` (`mcp_server_tool`). The optional named-tool
rules accept these and the double-separator forms used by other adapters, such
as `mcp__fetch__fetch`. Source fixture aliases are illustrative; catalog replay
translates them to Gemini native names. Match your actual server/tool registry
rather than assuming an illustrated alias exists.

Before relying on the integration, use a disposable workspace to check an allowed
harmless tool call and a denied harmless side effect through your installed
client, then independently inspect the side effect and JSONL. Synthetic replay
and an offline upstream dispatcher check are distinct from authenticated Google
live-client acceptance; this documentation makes no such live-client claim.
The pinned 0.66.0 native check uses the unmodified vendor runtime/tool seam,
including the full `HookSystem`, with a minimal Config facade and explicitly
fired events. It excludes actual CLI settings loading, trust/consent, and a
provider-driven session. This check is configured in native CI on Linux, Windows,
and macOS; consult the [verification record](verification.md#gemini-cli-adapter-v020-2026-10-29)
and workflow results for observed outcomes. It does not establish whole-client
acceptance or delivery of the complete event inventory in a live session.

Public sources, reviewed 2026-10-29:

- [Gemini CLI hook reference](https://geminicli.com/docs/hooks/reference/)
- [Hook configuration, management, and security](https://geminicli.com/docs/hooks/)
- [Gemini CLI configuration](https://geminicli.com/docs/get-started/configuration/)
- [Trusted folders](https://geminicli.com/docs/cli/trusted-folders/)
- [Pinned native shell selection](https://github.com/google-gemini/gemini-cli/blob/970413207732f5d4d8c50540c7fc359c44fdaaf2/packages/core/src/utils/shell-utils.ts)

## Cursor


> **Cursor also runs Claude Code's hooks.** Cursor loads `~/.claude/settings.json`
> hooks in addition to its own and sends them Cursor's payload. Since v0.4.2,
> aiguard's Claude hook recognizes these calls (`cursor_version`) and stays
> neutral, so Cursor's own aiguard hooks decide. Set up Cursor itself with
> `aiguard init --agent cursor` (the default `init` already does). Before v0.4.2,
> having both installed made Cursor deny every file write.
Build both workspace crates from this repository; keep the executable
and engine library adjacent. Activate an explicit state directory with `start`,
then print `config --agent cursor` using that same `--state` path. Review and merge
the version-1 `hooks` mapping into project `.cursor/hooks.json` or user
`~/.cursor/hooks.json`; do not replace existing hooks. Project commands run from
the project root; user commands run from `~/.cursor/`. Generated executable and
state paths are absolute. The CLI does not install Cursor or modify its settings.

The configuration uses a command string, ten-second `timeout`, an explicit
`--event` for each callback, and `failClosed: true` on `preToolUse`. For Windows
Desktop use PowerShell command quoting (`--shell powershell`); quoted executable
paths need the call operator. The tested Windows Desktop 3.27.22 installation used ARM64 Cursor with
the v0.3.0 x64 aiguard package under Windows emulation. This does not establish
Windows CLI execution behavior. Review the actual generated command on
your target platform rather than assuming shell dialects are interchangeable.

Complete normal workspace trust and hook review, then reload/restart the client
as required for its configuration source. Team/enterprise hooks may load
separately; the documented “Block until hooks are ready” setting addresses
startup loading. A printed config or aiguard `status` does not establish registration
or first-prompt coverage. User home hooks do not automatically propagate to cloud.

The explicit registry has **11 events**:

| Phase | Events | AI Agent Guardrails enforcement |
| --- | --- | --- |
| pre | `preToolUse` | Native tool denial |
| pre | `preCompact` | Observe only |
| post | `postToolUse`, `postToolUseFailure`, `afterAgentResponse` | Observe only |
| lifecycle | `sessionStart`, `sessionEnd`, `subagentStart`, `subagentStop`, `stop`, `workspaceOpen` | Observe only |

Only generic `preToolUse` is preventive here. Input requires `tool_name` and an
object `tool_input`. Cursor supplies `hook_event_name`; `workspaceOpen` can omit
session identifiers. Normal continuation is `{"permission":"allow"}`; denial is:

```json
{"permission":"deny","user_message":"Blocked by AI Agent Guardrails policy","agent_message":"Blocked by AI Agent Guardrails policy"}
```

`subagentStart` is deliberately observational but also returns explicit allow;
other observed events return `{}` without mutation or continuation instructions.
Dedicated shell/MCP/file gates, Tab events, prompt submission and thought streams
are excluded to avoid duplicate gates and content-heavy capture. Generic
`preToolUse` does not enforce `ask`, so aiguard does not use it.

Cursor documents invalid permission responses/invalid JSON and exit 2 as blocking.
Crashes, timeouts and other failures normally fail open; generated `failClosed`
requests denial for the preventive hook. Client invocation, config loading and
failure handling still require testing on the installed version. Preserve stdout
as one protocol response, with diagnostics on stderr.

Native tool names include `Shell`, `Read`, `Write`, `Grep`, `Delete`, `Task`, and
`MCP:<tool_name>`. Match the actual tool registry and arguments. Cloud initial
read-only turns run no hooks; later cloud hooks require a writable environment.
Cloud also lacks several local lifecycle events. Do not extend local gate or
lifecycle coverage to all cloud sessions from this registry alone.

Official sources retrieved **2026-10-29**:
[Cursor hooks](https://cursor.com/docs/hooks.md),
[CLI parameters and trust](https://cursor.com/docs/cli/reference/parameters.md),
and [CLI permissions](https://cursor.com/docs/cli/reference/permissions.md).
The latter permission files are separate from hook configuration.

Installed Desktop 3.27.22 on Windows 11 ARM64 build 26200.9168 loaded generated
PowerShell project hooks. A normal `Write` succeeded; a separate `.env` request
was blocked at its `Read` precheck by `protect-env-files`, leaving `.env` absent.
With aiguard stopped, a separate `.env.cursor-control-1029` write succeeded.
Observed events were `workspaceOpen`, `preToolUse`, `postToolUse`,
`postToolUseFailure`, `afterAgentResponse`, and `stop`. Pre/post rows carried
native session IDs; no native tool-call ID attribution is claimed. Restoring
policy blocked another Read precheck and left the restored-test path absent. See the [installed-client record](verification.md#installed-client-follow-up--october-29-2026).

## GitHub Copilot CLI

Use the same activated state directory when printing `config --agent copilot`.
The generated version-1 JSON has `type: "command"`, an absolute `exec`, separate
`args` including each `--event`, and `timeoutSec: 30`. This direct argv form is
**CLI-only**; it avoids shell parsing. Do not join args into a shell command or
combine `exec` with shell-command fields. On Windows use the actual `.exe`.
The generated config is not a Copilot cloud, IDE, or SDK callback integration.

Review and merge into `.github/hooks/*.json` in the repository or
`~/.copilot/hooks/*.json` (`%USERPROFILE%\.copilot\hooks` on Windows;
`COPILOT_HOME` can change the user root). Supported inline settings are another
upstream option; `config.json` is no longer a hooks source. Preserve existing
hooks. Complete normal workspace admission/trust, then **restart Copilot CLI**
after configuration changes. AI Agent Guardrails neither grants trust nor disables
client permissions. In sandboxed sessions, repository/user hook commands run
inside the sandbox: the executable, engine library and output directory must be
reachable under existing grants. Admin policy hooks have a separate host context.

The explicit camelCase registry has **12 events**:

| Phase | Events | AI Agent Guardrails enforcement |
| --- | --- | --- |
| pre | `preToolUse` | Native tool denial |
| pre | `userPromptSubmitted`, `preCompact` | Observe only |
| post | `postToolUse`, `postToolUseFailure` | Observe only |
| lifecycle | `sessionStart`, `sessionEnd`, `errorOccurred`, `agentStop`, `subagentStart`, `subagentStop`, `notification` | Observe only |

The callback does not guarantee an event discriminator; the generated command
always passes `--event`. aiguard accepts native `toolName` and object `toolArgs` or
one JSON-encoded object string, as shown in the official CLI guide. Malformed
strings, arrays/scalars and excessive nesting are rejected. PascalCase aliases
use a different snake_case protocol and are not accepted as equivalent events.
The documented `Notification` discriminator is accepted for native `notification`.

Only `preToolUse` is preventive. A successful policy check returns `{}` to leave
native approval in control; denial uses:

```json
{"permissionDecision":"deny","permissionDecisionReason":"Blocked by AI Agent Guardrails policy"}
```

Other registered events return `{}`. aiguard does not use stop hooks to force another
turn or rewrite results/prompts. `permissionRequest`, `userPromptTransformed`,
and undocumented events are excluded. Built-in general-purpose subagents can
omit subagent lifecycle callbacks; detached session-end delivery can be lost.

**Copilot command-hook timeouts always fail open**, including admin policy hooks;
there is no documented timeout fail-closed setting. Crashes and nonzero command
exits deny `preToolUse`, but malformed/contaminated stdout can yield default
behavior. A host-generated denial only helps if it arrives before the upstream
timeout. The generated 30-second timeout is not an enforcement guarantee.
HTTP hook failure behavior is different; aiguard generates command hooks.

The v0.3.1 parser accepts Copilot's bounded raw patch string only for exact
`toolName: "apply_patch"`. It validates the patch structure and evaluates all
Add, Update, Delete, and Move target paths, preserving the original input for
content matching and metadata-only capture. Object and JSON-encoded object
arguments remain supported; arbitrary strings remain invalid.

An installed Windows Copilot 1.0.105 session exposed this dialect: v0.3.0 rejected
a legitimate raw patch and denied the allowed positive control. The v0.3.1 fix
passed local parser and executable/library regressions, including a before-fix
falsifier. Authenticated Windows CLI 1.0.105 ARM64 then passed actual
`apply_patch` allow, deny, stopped-policy control, and restored-policy denial
using the v0.3.1 x64 aiguard under emulation. Its 16 metadata rows covered six event
types; session IDs were present, but native tool-call IDs were not established.
This does not establish all twelve events or timeout behavior.

Native tools include `bash`, `powershell`, `view`, `create`, `edit`, and
`apply_patch`. Keep native names in rules and review actual tool argument fields;
MCP names are not universally Claude-style `mcp__` names. Cloud hooks support a
different configuration subset without direct `exec`; do not copy this CLI
configuration into cloud and assume it is loaded.

Official sources retrieved **2026-10-29**:
[hook configuration](https://docs.github.com/en/copilot/reference/hooks-configuration),
[CLI setup and restart](https://docs.github.com/en/copilot/how-tos/copilot-cli/customize-copilot/use-hooks),
and [CLI reference](https://docs.github.com/en/copilot/reference/cli-command-reference).
No installed-client allow/deny or timeout outcome is inferred from adapter tests.

## Claude Cowork — plugin integration

`cowork` is a distinct native adapter, separate from `claude` and from
`claude-cowork-otel`. Official platform documentation explicitly says Cowork
loads `hooks/hooks.json`, and plugins may contain hooks without skills. This
supports the integration design. Desktop 4.29.0 was also tested through new
cloud tasks whose actual hook host was Linux x86_64 under `/home/claude`.
This is cloud runtime evidence, not execution of the macOS binary on the
Desktop host. It establishes no minimum Desktop version.

The explicit registry has **five events**:

| Phase | Events | AI Agent Guardrails enforcement |
| --- | --- | --- |
| pre | `PreToolUse` | Native tool denial |
| post | `PostToolUse`, `PostToolUseFailure` | Observe only |
| lifecycle | `SessionStart`, `SessionEnd` | Observe only |

Payloads use the documented Claude-style `hook_event_name`, `session_id`,
`tool_name`, and object `tool_input`. Only `PreToolUse` can deny, using the Claude
`hookSpecificOutput.permissionDecision: "deny"` response above. Other events
return `{}` and block matches are `would_block`. This limited registry does not
claim all Claude Code events occur in Cowork.

After building both crates and activating a state directory, print
`config --agent cowork` with that same state path. The output is the contents of
plugin **`hooks/hooks.json`**, with a top-level hooks map, matcher `.*`, absolute
executable `command` and separate `args`, including the explicit event. It uses
30-second timeouts and `onFailure: "block"` for the preventive hook. Preserve argv
boundaries; the presence of `args` selects direct execution, not a shell command.
On Windows the command must identify the actual executable, not a `.cmd` shim.
These are documented failure controls; missing-binary, malformed-stdout, and
timeout behavior still require qualification through the installed runtime.

Use the hooks-only package example under [`examples/cowork-plugin`](../examples/cowork-plugin).
Its manifest lives at `.claude-plugin/plugin.json`; review the generated hooks
and package them according to that example. The installed-client test bundled
the v0.3.0 Linux executable and adjacent engine under `scripts/runtime`, with a
plugin-relative wrapper generating state and callback configuration on that host.
Simply copying generated absolute macOS paths into a cloud plugin will not work.
Provision or bundle the matching executable/library where hooks actually execute. Do not put
binaries in top-level `bin/`: ordinary account-uploaded Cowork rejects that plugin
layout. No skill is required and a ZIP upload cannot establish binary reachability.

For ordinary account installations, review the package through **Customize >
Plugins > Add > Upload plugin ZIP**, then follow the installed Desktop's plugin
activation/reload or restart flow and start a new task. Preserve organization
controls and normal consent. Third-party-provider Desktop has separate managed
plugin paths and documents on-device Windows execution in a particular setup;
those details do not prove the execution host for every local/cloud Cowork task.
Verify access to the executable, engine, state, rules and output in the actual
runtime before relying on a denial. `status` alone does not prove plugin loading.

Official sources retrieved **2026-10-29**:
[platform support](https://claude.com/docs/plugins/platform-support.md),
[Cowork plugin guide](https://claude.com/docs/cowork/guide/plugins.md),
[plugin installation](https://support.claude.com/en/articles/13837440-use-plugins-in-cowork.md),
[third-party Desktop hooks](https://claude.com/docs/third-party/claude-desktop/extensions.md#plugin-hooks),
and [linked hook schema](https://code.claude.com/docs/en/plugins/components#hooks).
Separate Enterprise inference webhooks are a hosted product integration; they
are not implemented by this local adapter. Cowork OTel and Compliance feeds
remain observational regardless of plugin availability.

Installed Desktop 4.29.0 tasks invoked automatic exec and shell callbacks.
The prototype aiguard plugin exported 18 rows covering `SessionStart`, `PreToolUse`,
`PostToolUse`, and `PostToolUseFailure`: an ordinary `Write` succeeded, an `.env` write was denied before execution,
a stopped-policy control succeeded, and restoring policy denied another write.
The exported metadata ledger confirms two blocked Write calls with native session
and tool-use IDs. Independent native file listing confirmed both denied files
absent and the stopped-policy control present. A separate final packaged-helper run using the same v0.3.0 Linux binaries
recorded all five registered events, including `SessionEnd` and
`PostToolUseFailure`, with 32 metadata rows. Its allowed, denied, stopped-policy,
and restored-policy controls passed. This qualifies that exact helper/runtime;
A separate v0.3.1 CI-candidate package also passed allow/deny and stopped/restored
controls, with 18 rows across four event types. `SessionEnd` is not in that
snapshot; the earlier all-five-event result remains separately scoped. Tagged
release artifacts are separate builds. See the [installed-client record](verification.md#installed-client-follow-up--october-29-2026).

## Antigravity

Not supported yet. Google's Antigravity (App, IDE and the `agy` CLI) has its own
command hooks, separate from Gemini CLI's: global `~/.gemini/config/hooks.json` or
workspace `.agents/hooks.json`, a `PreToolUse` event that receives `toolCall.name`
and `toolCall.args` and can return `{"decision":"deny","reason":"..."}`, and file
tools such as `write_file`/`edit_file` with a `Path` argument. That is enough for
an aiguard adapter. Google's [hooks reference](https://antigravity.google/docs/hooks)
does not yet document timeout, crash or Windows behavior, so an adapter needs a
signed-in Antigravity install to verify its fail-closed behavior before it ships.
Do not point Gemini CLI configuration at Antigravity: the files and payloads differ.

## Evidence and limits

The registries in `crates/engine/src/adapters.rs` and its adapter modules drive
both parsing and printed configuration. Tests enumerate every subscribed event, reject explicit/native
event mismatches, validate vendor response shapes, and assert no registration
of operation-replacing hooks. `examples/events/*.json` are synthetic fixtures,
not captured user sessions. Normalization retains original input for policy
matching; the engine omits content by default and redacts opted-in content.
Native session/tool identifiers are optional, bounded, and never fabricated.

Synthetic tests and subprocess replay prove the adapter/host boundary. They do
not prove that an installed agent version invokes the hook, that trust/consent
was granted, or that every tool path is covered. Installed-client results are
separate from replay for every adapter. Live agent
acceptance needs an allowed harmless operation and a denied harmless operation
whose side effect is independently checked, plus an observed post/lifecycle
event on the exact client version and platform. The separate [verification record](verification.md) distinguishes observed live-client
results from these synthetic adapter checks.
AI Agent Guardrails is not a filesystem sandbox or an immutable security boundary.
