import { loadCatalog } from "./catalog";

export const repository = "https://github.com/magicsword-io/ai-agent-guardrails";
export const releaseVersion = "0.4.2";
export const releaseTag = `v${releaseVersion}`;
export const releaseURL = `${repository}/releases/tag/${releaseTag}`;
export const releaseAsset = (filename: string) =>
  `${repository}/releases/download/${releaseTag}/${filename}`;
export const downloads = [
  { id: "windows", name: "Windows", architecture: "x64", platform: "windows-x86_64" },
  { id: "linux", name: "Linux", architecture: "x64", platform: "linux-x86_64" },
  { id: "macos", name: "macOS", architecture: "Apple Silicon", platform: "macos-aarch64" },
].map((platform) => ({
  ...platform,
  filename: `aiguard-${releaseVersion}-${platform.platform}.zip`,
  url: releaseAsset(`aiguard-${releaseVersion}-${platform.platform}.zip`),
}));
/** MagicSword link with UTM tags, so visits from this site can be attributed. */
export const magicsword = (placement: string) =>
  `https://www.magicsword.io/?utm_source=aiagentguardrails&utm_medium=referral&utm_campaign=aiagentguardrails&utm_content=${placement}`;
export const source = (path: string) => `${repository}/blob/main/${path}`;
export const href = (path = "") =>
  `${import.meta.env.BASE_URL.replace(/\/$/, "")}/${path.replace(/^\//, "")}`;

const catalog = loadCatalog();
export const packs = catalog.packs.map((pack) => ({
  ...pack,
  url: source(`examples/rules/${pack.slug}.yaml`),
}));
export const rules = catalog.rules;
export const adapters = catalog.adapters;
export const telemetrySources = catalog.telemetrySources;
export const guides = catalog.guides;
export const ruleCount = rules.length;
export const adapterCount = adapters.length;
export const telemetryCount = telemetrySources.length;
export const defaultRuleCount = packs.find((pack) => pack.slug === "default")?.count ?? 0;
export const optionalRuleCount = ruleCount - defaultRuleCount;
