# AI Agent Guardrails by MagicSword

**Keep AI coding agents on the rails.** See what your agents ask their tools to
do, and block the risky requests before they run.

`aiguard` hooks into Claude Code, Codex, Gemini CLI, Cursor, Copilot CLI and more,
checks every tool request against readable YAML rules, and writes a local JSONL
log you can search or send to your SIEM. No account, no cloud service, nothing
leaves your machine. Open source under [Apache-2.0](LICENSE).

[aiagentguardrails.io](https://aiagentguardrails.io/) ·
[Quick start](#quick-start) · [Docs](docs/README.md)

## Quick start

**1. Download and extract** the ZIP for your computer, then open a terminal in
the extracted `aiguard-0.4.2-…` folder.

| Platform | ZIP |
| --- | --- |
| Windows x64 | [Download](https://github.com/magicsword-io/ai-agent-guardrails/releases/download/v0.4.2/aiguard-0.4.2-windows-x86_64.zip) |
| Linux x64 | [Download](https://github.com/magicsword-io/ai-agent-guardrails/releases/download/v0.4.2/aiguard-0.4.2-linux-x86_64.zip) |
| macOS Apple Silicon | [Download](https://github.com/magicsword-io/ai-agent-guardrails/releases/download/v0.4.2/aiguard-0.4.2-macos-aarch64.zip) |
| Claude Cowork (cloud) | [Download](https://github.com/magicsword-io/ai-agent-guardrails/releases/download/v0.4.2/aiguard-cowork-0.4.2.zip) · [Upload steps](examples/cowork-plugin/README.md) |

**2. Look first (optional).** The demo replays five made-up events. It changes
nothing on your machine.

```sh
chmod +x ./aiguard          # Linux and macOS only
./aiguard demo --output ./demo.jsonl
cat ./demo.jsonl
```

On Windows (PowerShell): `.\aiguard.exe demo --output .\demo.jsonl`, then
`Get-Content .\demo.jsonl`.

**3. Turn it on.**

```sh
./aiguard init              # Windows: .\aiguard.exe init
```

`init` finds the agents you have installed, shows exactly what it will change,
and asks before doing anything. It works the same on Windows, macOS and Linux
(checked in CI against throwaway folders). It then:

- copies aiguard to `~/.aiguard` (so you can delete the download folder),
- adds the default rules (blocks `.env`, `.aws/credentials`, SSH keys) at
  `~/.aiguard/rules.yaml`,
- adds aiguard hooks to each client's settings, keeping your existing settings and
  hooks, with a backup of every file it edits.

Run it again any time: it is safe to repeat. Use `--dry-run` to preview or
`--agent claude` to pick one client.

**4. Try it.** Restart your agent and approve the new hooks if it asks. **Codex
needs one extra step:** run `codex`, type `/hooks` and trust the aiguard hooks;
until you do, Codex silently skips them. Then ask the agent to create a file named
`.env`. aiguard should block it. See the decision in the log:

```sh
tail -f ~/.aiguard/events.jsonl      # Windows: Get-Content $HOME\.aiguard\events.jsonl -Wait
```

**Turn it off:** `~/.aiguard/bin/aiguard uninstall` (Windows:
`& "$HOME\.aiguard\bin\aiguard.exe" uninstall`) removes the hooks `init`
added, and only those, and stops collection. Your log and rules stay put. Hooks you
added by hand (Hermes, Cowork) are yours to remove.

### Notes for your platform

- **Windows** needs the latest
  [Microsoft Visual C++ v14 x64 Redistributable](https://learn.microsoft.com/en-us/cpp/windows/latest-supported-vc-redist#latest-supported-redistributable-version).
  Without it the program cannot start.
- **macOS** may block the unsigned download. See
  [Apple's guidance](https://support.apple.com/102445) and approve only a file
  you trust.
- Packages are unsigned; verify the download against the release's
  [SHA256SUMS](https://github.com/magicsword-io/ai-agent-guardrails/releases/download/v0.4.2/SHA256SUMS).
- Other CPUs (Intel Mac, Linux ARM64): [build from source](docs/building.md).

## Supported agents

| Agent | `init` sets it up | Can block risky tool calls |
| --- | --- | --- |
| Claude Code | yes | yes |
| Codex | yes | yes |
| Gemini CLI | yes | yes, before a tool runs (needs a Gemini API key or Vertex AI since June 2026) |
| Cursor | yes | yes |
| GitHub Copilot CLI | yes | yes, but a hook timeout fails open |
| Hermes | edit `config.yaml` ([guide](docs/agents.md#hermes-agent)) | yes |
| Claude Cowork | upload a plugin ([guide](examples/cowork-plugin/README.md)) | yes |
| Antigravity | not yet ([status](docs/agents.md#antigravity)) | - |

"Can block" means the client supports it. A block happens only where the client
calls the hook and honors the answer, so test an allowed action and a harmless
blocked one in your own client. Coverage differs by client version and operating
system: see [agent details and limits](docs/agents.md) and the
[verification record](docs/verification.md).

## What it records

One JSON line per tool request: agent, tool, decision (`allow`, `block`, or
`would_block`), matching rule IDs, and session IDs. Prompts and file contents are
**not** stored unless you opt in. Treat the log as sensitive anyway.

Rules are YAML you can read and change in `~/.aiguard/rules.yaml`; changes
apply on the next tool call. After editing, run
`~/.aiguard/bin/aiguard rules-check --rules ~/.aiguard/rules.yaml`: a
broken rules file makes aiguard block **every** tool call. Optional packs cover
credential stores, destructive commands, network activity and more.
See [rules](docs/rules.md), [SIEM fields](docs/siem.md), and
[other telemetry sources](docs/telemetry-sources.md) (OpenTelemetry and provider
audit feeds, observation only).

## Know the limits

- Hooks are cooperative. AI Agent Guardrails is **not** a sandbox, can't undo an action that
  already ran, and sees only what the client reports.
- Default rules are examples: they can miss indirect access and match harmless
  mentions.
- Redaction is best effort. Keep logs private and don't commit them.

## Learn more

[Documentation index](docs/README.md) · [Agent setup](docs/agents.md) ·
[Rules](docs/rules.md) · [Build from source](docs/building.md) ·
[Contributing](CONTRIBUTING.md) · [Website](https://aiagentguardrails.io/)
