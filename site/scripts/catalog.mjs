/**
 * Build-time inventory. Rule records come from examples/rules/*.yaml.
 * Adapter ids and events come from the engine registries. Telemetry source ids
 * come from the CLI source lists. Display copy is keyed by those ids and the
 * build fails if the two sets diverge.
 */
import { existsSync, readdirSync, readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { parse } from "yaml";

function findRoot(start) {
  let dir = start;
  while (true) {
    if (existsSync(join(dir, "Cargo.toml")) && existsSync(join(dir, "examples/rules"))) return dir;
    const parent = dirname(dir);
    if (parent === dir) return null;
    dir = parent;
  }
}

// Vite bundles this module during `astro build`, so import.meta.url is not a stable path.
const root =
  findRoot(fileURLToPath(new URL(".", import.meta.url))) ||
  findRoot(process.cwd());
if (!root) throw new Error("Could not find the repository root from the catalog loader");

const PACKS = [
  {
    slug: "default",
    title: "The essentials",
    category: "Default policy",
    description:
      "Direct .env and credential paths, shell references, a demo marker, and shell auditing.",
    number: "01",
  },
  {
    slug: "credential-stores",
    title: "Credential stores",
    category: "Optional pack",
    description:
      "Common cloud, Kubernetes, registry, Git, and SSH credential paths.",
    number: "02",
  },
  {
    slug: "destructive-operations",
    title: "Destructive operations",
    category: "Optional pack",
    description:
      "Explicit root deletion, hard resets, forced cleans and pushes, and raw-disk writes.",
    number: "03",
  },
  {
    slug: "execution-and-network",
    title: "Execution & network",
    category: "Optional pack",
    description:
      "Download-to-shell pipelines, uploads, remote access, and permission changes.",
    number: "04",
  },
  {
    slug: "agent-config-integrity",
    title: "Configuration integrity",
    category: "Optional pack",
    description:
      "Illustrated agent settings, instructions, hook files, and policy-file writes.",
    number: "05",
  },
  {
    slug: "restricted-tools",
    title: "Named tool controls",
    category: "Optional pack",
    description:
      "Selected MCP network, browser scripting, and delegation tool names.",
    number: "06",
  },
];

/** Order matches the README adapter table. Ids must match the Rust registries. */
const ADAPTER_COPY = {
  claude: {
    name: "Claude Code",
    summary:
      "Synchronous command hooks. config prints a snippet to merge into Claude Code settings. It does not edit those files, enable hooks, or approve trust.",
  },
  codex: {
    name: "Codex",
    summary:
      "Synchronous command hooks. config prints a snippet for review. It does not edit Codex settings or approve trust.",
  },
  hermes: {
    name: "Hermes",
    summary:
      "Native shell hooks, not the asynchronous gateway HOOK.yaml surface and not a Python plugin bridge.",
  },
  gemini: {
    name: "Gemini CLI",
    summary:
      "Gemini CLI command hooks. Model hooks are not registered. Antigravity is not supported.",
  },
  cursor: {
    name: "Cursor",
    summary:
      "Native command hooks. Recorded checks used Cursor Desktop 3.27.22 on Windows. Cloud initial read-only turns run no hooks.",
  },
  copilot: {
    name: "GitHub Copilot CLI",
    summary:
      "Copilot CLI command hooks, not an IDE or cloud integration. Recorded checks used Copilot CLI 1.0.105 on Windows. Upstream hook timeouts fail open.",
  },
  cowork: {
    name: "Claude Cowork",
    summary:
      "Hooks-only Cowork plugin using the Claude command-hook wire format. Recorded checks used Claude Desktop 4.29.0 cloud tasks. A host-machine executable path does not reach that Linux runtime.",
  },
};

/**
 * Wording follows docs/telemetry-sources.md. Ids and modes are checked against
 * crates/cli/src/telemetry/mod.rs.
 */
const TELEMETRY_COPY = {
  "claude-code-otel": {
    name: "Claude Code OTel",
    scope:
      "Claude Code runtime; authorized client use and shell, user, or managed telemetry configuration.",
    ingest: "OTLP import or local HTTP listener.",
  },
  "claude-cowork-otel": {
    name: "Claude Cowork OTel",
    scope:
      "Cowork runtime; a Team or Enterprise admin configures its own destination.",
    ingest: "OTLP import or an HTTP listener behind a reachable collector.",
  },
  "codex-otel": {
    name: "Codex OTel",
    scope:
      "Codex runtime; authorized client use and user or managed [otel] configuration.",
    ingest: "OTLP import or local HTTP listener.",
  },
  "cursor-runtime": {
    name: "Cursor runtime OTel",
    scope: "Cursor server-side runtime export; Enterprise team admin.",
    ingest: "OTLP import or an HTTP listener behind a public HTTPS collector.",
  },
  "copilot-otel": {
    name: "Copilot OTel",
    scope:
      "Supported Copilot client runtime; local config or an enterprise-managed telemetry policy.",
    ingest: "OTLP import or local HTTP listener.",
  },
  "cursor-audit": {
    name: "Cursor audit",
    scope:
      "Cursor account and team changes; Enterprise and team Admin API access.",
    ingest: "Provider JSON or JSONL import, and a bounded API poll.",
  },
  "copilot-audit": {
    name: "Copilot audit",
    scope:
      "GitHub Copilot audit category; Business or Enterprise entitlement and audit-read access.",
    ingest: "Provider JSON or JSONL import, and a bounded API poll.",
  },
  "copilot-session": {
    name: "Copilot session stream",
    scope:
      "GitHub streamed request and response records; eligible enterprise session-streaming preview.",
    ingest: "Provider JSON or JSONL import. There is no session-content API poll.",
  },
  "anthropic-compliance": {
    name: "Anthropic Compliance",
    scope:
      "Anthropic Activity Feed; an enabled Compliance API and read:compliance_activities.",
    ingest: "Provider JSON or JSONL import, and a bounded API poll.",
  },
  "openai-audit": {
    name: "OpenAI API Platform audit",
    scope:
      "OpenAI API Platform user and configuration activity; an organization Admin API key.",
    ingest: "Provider JSON or JSONL import, and a bounded API poll.",
  },
  "google-gemini": {
    name: "Gemini in Workspace",
    scope:
      "Gemini usage in Workspace applications; a supported Workspace edition and authorized Reports API access.",
    ingest: "Provider JSON or JSONL import, and a bounded API poll.",
  },
};

export const guides = [
  {
    slug: "claude-code-hooks",
    title: "Claude Code hooks security",
    description:
      "What Claude Code command hooks can and cannot do in AI Agent Guardrails: preventive events, the denial response, and why this is not a sandbox.",
  },
  {
    slug: "audit-logging",
    title: "Audit logging for coding agents",
    description:
      "How AI Agent Guardrails writes local JSONL for hook decisions and observation-only telemetry, and which retention and shipping controls it leaves to you.",
  },
];

function sameSet(label, actual, expected) {
  const left = [...actual].sort();
  const right = [...expected].sort();
  if (left.join("\0") !== right.join("\0")) {
    throw new Error(
      `${label} ids do not match the repo registry.\n  parsed: ${left.join(", ")}\n  copy: ${right.join(", ")}`,
    );
  }
}

function eventBlocks(source) {
  const blocks = new Map();
  const arrays =
    source.matchAll(/const\s+([A-Z_]+):\s*&\[EventSpec\]\s*=\s*&\[([\s\S]*?)\];/g);
  for (const match of arrays) {
    const events = [...match[2].matchAll(/event\(\s*"([^"]+)"\s*,\s*"([^"]+)"\s*,\s*(true|false)\s*\)/g)].map(
      (event) => ({
        name: event[1],
        phase: event[2],
        enforceable: event[3] === "true",
      }),
    );
    if (!events.length) throw new Error(`No events parsed from ${match[1]}`);
    blocks.set(match[1], events);
  }
  return blocks;
}

function adapterBindings(source) {
  const bindings = new Map();
  for (const match of source.matchAll(/"([a-z]+)"\s*=>\s*Ok\(([A-Z_]+)\)/g)) {
    bindings.set(match[1], match[2]);
  }
  return bindings;
}

function loadAdapters() {
  const engine = readFileSync(join(root, "crates/engine/src/adapters.rs"), "utf8");
  const native = readFileSync(
    join(root, "crates/engine/src/adapters/native.rs"),
    "utf8",
  );
  const blocks = new Map([...eventBlocks(engine), ...eventBlocks(native)]);
  const bindings = new Map([
    ...adapterBindings(engine),
    ...adapterBindings(native),
  ]);
  const ids = [...bindings.keys()];
  sameSet("adapter", ids, Object.keys(ADAPTER_COPY));
  return Object.keys(ADAPTER_COPY).map((id) => {
    const block = bindings.get(id);
    const events = blocks.get(block);
    if (!events) throw new Error(`No event registry for adapter ${id} (${block})`);
    return {
      id,
      name: ADAPTER_COPY[id].name,
      summary: ADAPTER_COPY[id].summary,
      events,
      enforceable: events.filter((event) => event.enforceable).map((event) => event.name),
    };
  });
}

function stringList(source, name) {
  const match = source.match(
    new RegExp(`const ${name}: &\\[&str\\] = &\\[([\\s\\S]*?)\\];`),
  );
  if (!match) throw new Error(`Missing ${name} in telemetry/mod.rs`);
  const ids = [...match[1].matchAll(/"([a-z0-9-]+)"/g)].map((item) => item[1]);
  if (!ids.length) throw new Error(`No ids parsed from ${name}`);
  return ids;
}

function loadTelemetry(source) {
  for (const marker of [
    '"modes":["import","listen"]',
    '"modes":["import","poll"]',
    '"id":"copilot-session","modes":["import"]',
    '"enforcement":"observe_only"',
  ]) {
    if (!source.includes(marker)) {
      throw new Error(`telemetry/mod.rs no longer contains ${marker}`);
    }
  }
  const otlp = stringList(source, "OTLP_SOURCES");
  const poll = stringList(source, "POLL_SOURCES");
  if (otlp.includes("copilot-session") || poll.includes("copilot-session")) {
    throw new Error("copilot-session moved into an unexpected source list");
  }
  const ids = [...otlp, ...poll, "copilot-session"];
  sameSet("telemetry", ids, Object.keys(TELEMETRY_COPY));
  const modesFor = (id) => {
    if (otlp.includes(id)) return ["import", "listen"];
    if (poll.includes(id)) return ["import", "poll"];
    return ["import"];
  };
  return ids.map((id) => ({
    id,
    name: TELEMETRY_COPY[id].name,
    scope: TELEMETRY_COPY[id].scope,
    ingest: TELEMETRY_COPY[id].ingest,
    modes: modesFor(id),
    enforcement: "observe_only",
  }));
}

function optionalStrings(value, field, file) {
  if (value == null) return null;
  if (!Array.isArray(value) || value.some((item) => typeof item !== "string" || !item)) {
    throw new Error(`${file} has an invalid ${field} selector`);
  }
  return value;
}

function optionalPattern(value, field, file) {
  if (value == null) return null;
  if (typeof value !== "string" || !value) {
    throw new Error(`${file} has an invalid ${field}`);
  }
  return value;
}

function loadPacks() {
  const directory = join(root, "examples/rules");
  const files = readdirSync(directory).filter((name) => name.endsWith(".yaml")).sort();
  const expected = PACKS.map((pack) => `${pack.slug}.yaml`).sort();
  if (files.join("\0") !== expected.join("\0")) {
    throw new Error(
      `Rule pack files do not match the catalog.\n  files: ${files.join(", ")}\n  catalog: ${expected.join(", ")}`,
    );
  }
  const seen = new Set();
  return PACKS.map((pack) => {
    const filename = `${pack.slug}.yaml`;
    const yaml = readFileSync(join(directory, filename), "utf8");
    const parsed = parse(yaml);
    if (parsed?.version !== 1 || !Array.isArray(parsed.rules)) {
      throw new Error(`Invalid policy document: ${filename}`);
    }
    const rules = parsed.rules.map((rule) => {
      if (typeof rule?.id !== "string" || !rule.id) {
        throw new Error(`Missing rule id in ${filename}`);
      }
      if (rule.action !== "audit" && rule.action !== "block") {
        throw new Error(`${filename} rule ${rule.id} has action ${rule.action}`);
      }
      if (seen.has(rule.id)) throw new Error(`Duplicate rule id ${rule.id}`);
      seen.add(rule.id);
      return {
        id: rule.id,
        description: typeof rule.description === "string" ? rule.description : "",
        action: rule.action,
        agents: optionalStrings(rule.agents, "agents", filename),
        events: optionalStrings(rule.events, "events", filename),
        tool_pattern: optionalPattern(rule.tool_pattern, "tool_pattern", filename),
        path_pattern: optionalPattern(rule.path_pattern, "path_pattern", filename),
        content_pattern: optionalPattern(rule.content_pattern, "content_pattern", filename),
        pack: pack.slug,
        packTitle: pack.title,
        sourcePath: `examples/rules/${filename}`,
      };
    });
    return { ...pack, yaml, rules, ids: rules.map((rule) => rule.id), count: rules.length };
  });
}

function build() {
  const packs = loadPacks();
  const rules = packs.flatMap((pack) => pack.rules);
  const telemetrySource = readFileSync(
    join(root, "crates/cli/src/telemetry/mod.rs"),
    "utf8",
  );
  return {
    packs,
    rules,
    adapters: loadAdapters(),
    telemetrySources: loadTelemetry(telemetrySource),
    guides,
  };
}

let cached;
export function loadCatalog() {
  if (!cached) cached = build();
  return cached;
}

/** Shipped rules whose agent selector includes this adapter, or sets no agent list. */
export function rulesForAdapter(adapterId, rules) {
  return rules.filter((rule) => !rule.agents || rule.agents.includes(adapterId));
}
