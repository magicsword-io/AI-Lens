/**
 * Public site settings.
 * SITE_URL and BASE_PATH override the defaults. The canonical host is also the
 * www → apex destination in vercel.json; keep those two in sync.
 */
export const DEFAULT_SITE_URL = "https://aiagentguardrails.io";

export const PRODUCT_NAME = "AI Agent Guardrails";
export const FORMER_NAME = "AI Lens";
export const ORGANIZATION_NAME = "MagicSword";
/** Apex magicsword.io permanently redirects here. */
export const ORGANIZATION_URL = "https://www.magicsword.io/";
export const REPOSITORY_URL = "https://github.com/magicsword-io/AI-Lens";
export const ORGANIZATION_SAME_AS = [
  "https://github.com/magicsword-io",
  REPOSITORY_URL,
];

export const HOME_TITLE =
  "AI Agent Guardrails: Block & Audit Coding Agent Tool Calls | MagicSword";
export const HOME_DESCRIPTION =
  "Cooperative hooks for AI coding agents. Reviewable YAML rules audit or block supported tool calls, and local JSONL keeps an audit trail. Not an OS sandbox.";
export const HOME_H1 = "Guardrails for AI coding agents";
export const HOME_SUBTITLE =
  "Open-source YAML policies and local audit logs, using cooperative agent hooks.";
export const SHARE_IMAGE = "share.png";
export const SHARE_IMAGE_ALT =
  "AI Agent Guardrails by MagicSword. Open-source YAML policies and local audit logs for AI coding agents.";
export const SHARE_WIDTH = 1200;
export const SHARE_HEIGHT = 630;

export function siteURL() {
  return (process.env.SITE_URL || DEFAULT_SITE_URL).replace(/\/+$/, "");
}

/** Always starts and ends with a slash. */
export function basePath() {
  const raw = process.env.BASE_PATH;
  let base = raw == null || raw === "" ? "/" : raw;
  if (!base.startsWith("/")) base = `/${base}`;
  if (!base.endsWith("/")) base = `${base}/`;
  return base;
}

/** Absolute URL of an HTML page, with the trailing slash the site uses. */
export function pageURL(path = "") {
  const base = basePath().replace(/\/$/, "");
  const suffix = String(path).replace(/^\/+|\/+$/g, "");
  return suffix ? `${siteURL()}${base}/${suffix}/` : `${siteURL()}${base}/`;
}

/** Absolute URL of a file under the site root (no added trailing slash). */
export function assetURL(path) {
  const base = basePath().replace(/\/$/, "");
  const suffix = String(path).replace(/^\/+/, "");
  return `${siteURL()}${base}/${suffix}`;
}

export function pageTitle(label) {
  return `${label} | ${PRODUCT_NAME}`;
}
