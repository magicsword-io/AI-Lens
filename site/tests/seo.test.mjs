import assert from "node:assert/strict";
import { existsSync, readFileSync, readdirSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";
import { loadCatalog } from "../scripts/catalog.mjs";
import {
  DEFAULT_SITE_URL,
  HOME_DESCRIPTION,
  HOME_SUBTITLE,
  assetURL,
  pageURL,
} from "../scripts/site.mjs";

const dist = join(import.meta.dirname, "../dist");
const catalog = loadCatalog();

function escapeRegExp(value) {
  return value.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
}

function read(path) {
  const file = join(dist, path);
  assert.ok(existsSync(file), `missing build output ${path}`);
  return readFileSync(file, "utf8");
}

function jsonLd(html) {
  const blocks = [...html.matchAll(/<script type="application\/ld\+json">([\s\S]*?)<\/script>/g)];
  assert.ok(blocks.length >= 1, "page is missing JSON-LD");
  return blocks.map((match) => JSON.parse(match[1]));
}

function types(html) {
  return jsonLd(html).flatMap((block) => block["@graph"].map((node) => node["@type"]));
}

test("catalog counts come from the rule, adapter, and telemetry registries", () => {
  assert.equal(new Set(catalog.rules.map((rule) => rule.id)).size, catalog.rules.length);
  assert.equal(new Set(catalog.adapters.map((adapter) => adapter.id)).size, catalog.adapters.length);
  assert.equal(
    new Set(catalog.telemetrySources.map((source) => source.id)).size,
    catalog.telemetrySources.length,
  );
  assert.ok(catalog.rules.length > 0);
  assert.ok(catalog.adapters.length > 0);
  assert.ok(catalog.telemetrySources.length > 0);
  assert.ok(catalog.adapters.every((adapter) => adapter.events.length > 0));
  assert.ok(catalog.telemetrySources.every((source) => source.enforcement === "observe_only"));
  console.log(
    `catalog rules=${catalog.rules.length} adapters=${catalog.adapters.length} telemetry=${catalog.telemetrySources.length}`,
  );
});

test("vercel.json sends www to the default apex", () => {
  const config = JSON.parse(readFileSync(join(import.meta.dirname, "../vercel.json"), "utf8"));
  const redirect = config.redirects.find((item) =>
    item.has?.some((check) => check.value === "www.aiagentguardrails.io"),
  );
  assert.ok(redirect, "missing www redirect");
  assert.equal(redirect.destination, `${DEFAULT_SITE_URL}/:path*`);
  assert.equal(redirect.permanent, true);
  assert.equal(
    config.redirects.some((item) => JSON.stringify(item).includes("aiagentguardrails.com")),
    false,
  );
});

test("build output has sitemap, robots, canonical, JSON-LD, and llms.txt", () => {
  assert.ok(existsSync(dist), "run npm run build before npm test");
  const robots = read("robots.txt");
  assert.match(robots, /User-agent: GPTBot/);
  assert.match(robots, /User-agent: OAI-SearchBot/);
  assert.match(robots, /User-agent: ClaudeBot/);
  assert.match(robots, /User-agent: PerplexityBot/);
  assert.match(robots, /Allow: \//);
  assert.match(robots, new RegExp(`Sitemap: ${assetURL("sitemap-index.xml")}`));

  const llms = read("llms.txt");
  const full = read("llms-full.txt");
  for (const rule of catalog.rules) assert.ok(llms.includes(rule.id), rule.id);
  for (const adapter of catalog.adapters) assert.ok(llms.includes(adapter.id), adapter.id);
  for (const source of catalog.telemetrySources) assert.ok(llms.includes(source.id), source.id);
  assert.ok(full.length > llms.length);
  assert.match(llms, new RegExp(escapeRegExp(pageURL("rules/protect-env-files"))));

  const png = readFileSync(join(dist, "share.png"));
  assert.equal(png.subarray(0, 8).toString("hex"), "89504e470d0a1a0a");
  assert.equal(png.readUInt32BE(16), 1200);
  assert.equal(png.readUInt32BE(20), 630);

  const home = read("index.html");
  const canonical = pageURL();
  assert.match(home, new RegExp(`<link rel="canonical" href="${escapeRegExp(canonical)}">`));
  assert.match(home, /property="og:title"/);
  assert.match(home, /property="og:description"/);
  assert.match(home, /property="og:type" content="website"/);
  assert.match(home, new RegExp(`property="og:url" content="${escapeRegExp(canonical)}"`));
  assert.match(home, /property="og:image"/);
  assert.match(home, /property="og:image:type" content="image\/png"/);
  assert.match(home, /property="og:image:alt"/);
  assert.match(home, /property="og:image:width" content="1200"/);
  assert.match(home, /property="og:image:height" content="630"/);
  assert.match(home, /name="twitter:card" content="summary_large_image"/);
  assert.match(home, /name="twitter:image"/);
  assert.match(home, /name="twitter:image:alt"/);
  assert.match(home, /rel="sitemap"/);
  assert.match(home, /rel="describedby"/);
  assert.match(home, /rel="alternate"/);
  assert.match(home, /Guardrails for <span>AI coding agents<\/span>/);
  assert.ok(home.includes(HOME_SUBTITLE));
  assert.ok(home.includes(HOME_DESCRIPTION));
  assert.match(home, /Formerly called AI Lens/);
  assert.doesNotMatch(home, /googletagmanager\.com/);
  const homeTypes = types(home);
  assert.ok(homeTypes.includes("WebSite"));
  assert.ok(homeTypes.includes("Organization"));
  assert.ok(homeTypes.includes("SoftwareApplication"));
  const software = jsonLd(home)[0]["@graph"].find((node) => node["@type"] === "SoftwareApplication");
  assert.equal(software.applicationCategory, "SecurityApplication");
  assert.equal(software.license.endsWith("/LICENSE"), true);
  assert.equal(software.codeRepository, "https://github.com/magicsword-io/AI-Lens");
  assert.equal(software.url, canonical);
  assert.equal(software.aggregateRating, undefined);
  const organization = jsonLd(home)[0]["@graph"].find((node) => node["@type"] === "Organization");
  assert.deepEqual(organization.sameAs, [
    "https://github.com/magicsword-io",
    "https://github.com/magicsword-io/AI-Lens",
  ]);

  const rule = read("rules/protect-env-files/index.html");
  const ruleTypes = types(rule);
  assert.ok(ruleTypes.includes("TechArticle"));
  assert.ok(ruleTypes.includes("BreadcrumbList"));
  assert.equal(ruleTypes.includes("SoftwareApplication"), false);
  assert.match(rule, /property="og:type" content="article"/);
  assert.match(rule, /<nav class="breadcrumbs"/);

  const agent = read("agents/claude/index.html");
  assert.ok(types(agent).includes("TechArticle"));
  assert.match(agent, /PreToolUse/);

  const source = read("telemetry/claude-code-otel/index.html");
  assert.ok(types(source).includes("BreadcrumbList"));
  assert.match(source, /observe_only/);

  for (const guide of catalog.guides) {
    const html = read(`guides/${guide.slug}/index.html`);
    assert.ok(types(html).includes("TechArticle"));
    assert.ok(html.includes(guide.title));
  }

  const index = read("sitemap-index.xml");
  assert.match(index, /<sitemapindex/);
  const nested = [...index.matchAll(/<loc>([^<]+)<\/loc>/g)].map((match) => match[1]);
  assert.ok(nested.length >= 1);
  const locs = nested.flatMap((url) => {
    const name = url.slice(url.lastIndexOf("/") + 1);
    return [...read(name).matchAll(/<loc>([^<]+)<\/loc>/g)].map((match) => match[1]);
  });
  const expected = [
    pageURL(),
    pageURL("getting-started"),
    pageURL("rules"),
    pageURL("agents"),
    pageURL("telemetry"),
    pageURL("guides"),
    ...catalog.rules.map((rule) => pageURL(`rules/${rule.id}`)),
    ...catalog.adapters.map((adapter) => pageURL(`agents/${adapter.id}`)),
    ...catalog.telemetrySources.map((source) => pageURL(`telemetry/${source.id}`)),
    ...catalog.guides.map((guide) => pageURL(`guides/${guide.slug}`)),
  ];
  for (const url of expected) assert.ok(locs.includes(url), url);
  assert.equal(locs.length, expected.length);

  const htmlFiles = [];
  const walk = (directory) => {
    for (const name of readdirSync(directory, { withFileTypes: true })) {
      const path = join(directory, name.name);
      if (name.isDirectory()) walk(path);
      else if (name.name.endsWith(".html")) htmlFiles.push(path);
    }
  };
  walk(dist);
  for (const file of htmlFiles) {
    const html = readFileSync(file, "utf8");
    for (const block of jsonLd(html)) {
      assert.equal(block["@context"], "https://schema.org");
      assert.equal(
        block["@graph"].some((node) => node.aggregateRating || node["@type"] === "AggregateRating"),
        false,
        file,
      );
    }
  }
});
