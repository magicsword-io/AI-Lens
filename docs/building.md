# Build from source

Most people should use the [release ZIPs](../README.md#quick-start). Build from
source for another CPU (Intel Mac, Linux ARM64), to try unreleased changes, or to
develop.

You need current stable [Rust](https://rustup.rs/). Python 3.9+ is only needed to
build the distributable package and run the repository checks, not to run aiguard.

```sh
git clone https://github.com/magicsword-io/ai-agent-guardrails.git
cd ai-agent-guardrails
cargo build --locked --workspace
./target/debug/aiguard demo --output demo.jsonl
./target/debug/aiguard init --dry-run
```

On Windows, run `.\target\debug\aiguard.exe` instead.

Build **both** workspace crates. The executable loads its engine library from the
same folder at run time:

| OS | Executable | Engine library |
| --- | --- | --- |
| Linux | `aiguard` | `libaiguard_engine.so` |
| macOS | `aiguard` | `libaiguard_engine.dylib` |
| Windows | `aiguard.exe` | `aiguard_engine.dll` |

`init` copies both files to `~/.aiguard/bin`, so a source build works from
there like a downloaded one.

## Make a package

```sh
cargo build --locked --workspace --release
python3 scripts/package.py          # Windows: python scripts/package.py
```

The ZIP, manifest and checksums land in `dist/`. Packages contain the executable,
its engine library, example rules and these docs. They are unsigned.

## Next steps

[Contributing](../CONTRIBUTING.md) lists the checks to run before a pull request.
[Architecture](architecture.md) explains the executable and engine split.
[Releases](releases.md) covers tagged builds.
