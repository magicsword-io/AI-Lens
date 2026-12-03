# Set up by hand

[`aiguard init`](../README.md#quick-start) is the easy way. Set up by hand when
you want full control: a different folder layout, a project-level settings file,
a client `init` cannot edit (Hermes, Cowork), or a settings file with comments that
`init` refuses to rewrite.

Commands run from the extracted package folder (Windows: `.\aiguard.exe`).
Use **absolute** paths: agents run aiguard from their own working directory.

```sh
# 1. Turn collection on for a state folder (no background process is started).
./aiguard --state /abs/aiguard-state start \
  --output /abs/events.jsonl --rules /abs/default.yaml

# 2. Print the hooks for one client. Nothing is edited.
./aiguard --state /abs/aiguard-state config --agent claude

# 3. Check aiguard's own state.
./aiguard --state /abs/aiguard-state status
```

`--agent` takes `claude`, `codex`, `hermes`, `gemini`, `cursor`, `copilot` or
`cowork`. On Windows, Claude/Codex/Cursor can use `--shell powershell`; other
clients use their native invocation.

Review the printed JSON, then merge its `hooks` entries into the client's settings
yourself. Keep your existing hooks, complete the client's trust prompts, and
restart it. The per-client file locations, events and caveats are in
[agent setup](agents.md).

Two things to remember:

- Install hooks where the tools actually run. A hook on your laptop does not
  cover a remote VM or cloud runner.
- `status` shows aiguard's state only. It cannot tell whether a client called a hook.
  Test one allowed action and one harmless blocked action in the real client.

## Turn it off

```sh
./aiguard --state /abs/aiguard-state stop
```

`stop` disables collection and rules for that state folder but leaves your logs and
the client hooks in place. Remove the hook entries from the client's settings to
uninstall completely. (`aiguard uninstall` does this for anything `init`
installed.)
