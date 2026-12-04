# Native releases

[Download the current release](https://github.com/magicsword-io/ai-agent-guardrails/releases/latest)
or use the [setup guide](https://aiagentguardrails.io/getting-started/).
ZIPs currently target Windows x64, Linux x64 and macOS Apple Silicon. Other
architectures require a source build. Packages are unsigned.

## v0.4.2

v0.4.2 closes a Codex gap found on a Windows 11 test machine: path rules now see
the files a Codex `apply_patch` creates or edits. See the
[release notes](releases/v0.4.2.md).

## v0.4.1

v0.4.1 makes website publication part of the release: once the downloads are
public, the Release workflow rebuilds aiagentguardrails.io. See the
[release notes](releases/v0.4.1.md).

## v0.4.0

v0.4.0 renames the project to AI Agent Guardrails (`aiguard`) and adds one-step
setup with `aiguard init` / `aiguard uninstall`. See the
[release notes](releases/v0.4.0.md).

## v0.3.1 patch qualification

v0.3.1 fixes the raw `apply_patch` argument dialect observed in Windows Copilot
CLI 1.0.105. v0.3.0 denied a legitimate edit before it could satisfy the allowed
control. The fix keeps parsing strict and checks every patch target path.
Local checks passed 99 Rust tests and 112 executable/library assertions, including
nine new raw-patch cases and a before-fix falsifier. Windows Copilot CLI 1.0.105
and Cowork cloud tasks passed native allow/deny and stopped/restored-policy checks
with v0.3.1 CI-candidate packages. See [verification](verification.md) for tested
versions and artifact identities. The [release notes](releases/v0.3.1.md) cover
the new uploadable Cowork ZIP and separate tagged-build provenance.

## Publish a version

1. Update the workspace version in `Cargo.toml` and both workspace entries in
   `Cargo.lock`. Add `docs/releases/vX.Y.Z.md` and update the website's central
   release data and README links.
2. Review and merge the change into main after native and website checks pass.
3. Tag that main commit and push the tag: `git tag vX.Y.Z COMMIT`, then
   `git push https://github.com/magicsword-io/ai-agent-guardrails.git vX.Y.Z`.
4. Nothing else. Vercel deploys every push to main, but
   `site/scripts/vercel-ignore.mjs` skips publishing until that version's public
   ZIPs exist, so the version-bump merge itself is skipped and the live site never
   links to unavailable downloads. As its last step, Release calls the Vercel deploy
   hook stored in the `VERCEL_DEPLOY_HOOK` repository secret, which rebuilds main
   with the new downloads. If that step fails, the release is still published;
   redeploy from the Vercel project `aiagentguardrails` (team `d1vious-projects`).

The Release workflow validates the tag/version and main ancestry, then calls the
same native and website CI used for pull requests. It packages and runs the
extracted CLI with its adjacent engine on each platform. Publication waits for
every job to pass, verifies three native packages plus the Linux-based Cowork
plugin ZIP and their checksums/provenance,
creates a draft, uploads all ZIPs plus aggregate checksums/provenance, and
publishes it. It never overwrites an existing release.

Only the publisher receives release-write permission. Artifacts come from that
workflow run, not a pull-request or a separately selected build. Re-run a failed
build only after diagnosing its first failure. If upload fails, inspect and
remove the incomplete draft before a deliberate retry; published versions must
never silently change. Withdraw a faulty release and publish a new version.

Build provenance records the exact source, committed Cargo.lock hash (plus the
checkout hash, which can differ with Windows line endings), compiler, runner
image, architecture, native binary/library hashes and ZIP hashes. Cowork plugin
provenance also records the source Linux ZIP, packaging helpers, launcher, and
each plugin member. These records
and SHA256SUMS identify artifacts; they do not provide code signing or notarization.
