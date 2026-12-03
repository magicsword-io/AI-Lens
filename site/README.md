# AI Agent Guardrails website

Static Astro site for AI Agent Guardrails by MagicSword, served from Vercel at
`https://aiagentguardrails.io`.

The canonical host and base path default to `https://aiagentguardrails.io` and
`/`. Override them with `SITE_URL` or `BASE_PATH` when a deployment needs a
different origin or prefix.

Rule, adapter, and telemetry counts are read from the repository at build time.
`npm run build` also writes `public/llms.txt`, `public/llms-full.txt`, and
`public/robots.txt` from that data. Do not edit those three files by hand.

Analytics load only when `PUBLIC_GTM_ID` is set to a container id such as
`GTM-XXXX`. Nothing is sent when the variable is unset. Do not commit an id.
Links to magicsword.io carry `utm_source=aiagentguardrails` tags; see
`magicsword()` in `src/data/project.ts`.

Use Node 24 or later from this directory:

```sh
npm ci
npm run check
npm run build
npm test
npm run dev
```

Open `http://localhost:4321/`. `npm run preview` serves the built output.
Generated `dist/`, `.astro/`, and `node_modules/` are ignored.

## Hosting

CI checks, builds and tests the site on every pull request. Vercel hosts it:
team `d1vious-projects`, project `aiagentguardrails`, root directory `site/`.
`vercel.json` sets the build, trailing slashes, security headers, the
`llms.txt` headers, and the `www.aiagentguardrails.io` → apex redirect.

Deploy with `vercel deploy --prod` from this directory after a release is
published. For Git-triggered builds, `scripts/vercel-ignore.mjs` skips the
deployment until the version in `src/data/project.ts` has public downloads on
GitHub, so the site never links to missing ZIPs. Check the main routes on the
deployment URL before calling it live.

## Assets

`public/share.png` is the 1200×630 share image. Regenerate it with
`python3 scripts/build-share-image.py` when Pillow and Inter are available.

Download cards use the version and platform assets in `src/data/project.ts`.
Update that release data together with the published ZIPs and `SHA256SUMS`.

Brand reference: [LOLSkills](https://github.com/magicsword-io/lolskills).
`public/magicsword-logo.svg` is the MagicSword brand asset reused from that
repository. Project code is Apache-2.0. MagicSword branding remains its owner's
identity.
