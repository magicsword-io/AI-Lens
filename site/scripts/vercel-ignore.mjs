// Vercel "Ignored Build Step": exit 0 skips the deployment, exit 1 builds it.
// Skip only when GitHub definitively says this version's downloads are not
// published yet, so the live site never links to missing ZIPs. Any other error
// builds, so an API hiccup cannot freeze the website.
import { readFileSync } from "node:fs";

const data = readFileSync(new URL("../src/data/project.ts", import.meta.url), "utf8");
const version = data.match(/export const releaseVersion = "([^"]+)";/)?.[1];
const repo = data.match(/export const repository = "https:\/\/github\.com\/([^"]+)";/)?.[1];
if (!version || !repo) {
  console.log("release data not found; building");
  process.exit(1);
}
const expected = [
  "SHA256SUMS",
  `aiguard-cowork-${version}.zip`,
  ...["linux-x86_64", "windows-x86_64", "macos-aarch64"].map((t) => `aiguard-${version}-${t}.zip`),
];
try {
  const response = await fetch(`https://api.github.com/repos/${repo}/releases/tags/v${version}`, {
    headers: { accept: "application/vnd.github+json", "user-agent": "aiguard-site-build" },
  });
  if (response.status === 404) {
    console.log(`v${version} is not released yet; skipping deployment`);
    process.exit(0);
  }
  if (!response.ok) throw new Error(`GitHub API ${response.status}`);
  const release = await response.json();
  const names = new Set((release.assets ?? []).map((a) => a.name));
  const missing = expected.filter((name) => !names.has(name));
  if (release.draft || release.prerelease || missing.length) {
    console.log(`v${version} downloads incomplete (${missing.join(", ") || "draft"}); skipping deployment`);
    process.exit(0);
  }
  console.log(`v${version} downloads are public; building`);
  process.exit(1);
} catch (error) {
  console.log(`release check failed (${error.message}); building`);
  process.exit(1);
}
