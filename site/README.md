# AI Agent Guardrails website

Static Astro site for AI Agent Guardrails by MagicSword. The project was formerly called AI Lens. The executable remains `agent-lens`.

The canonical host is `https://aiagentguardrails.io` with `BASE_PATH=/`. Override either with `SITE_URL` or `BASE_PATH` when a deployment needs a different origin or prefix. GitHub Pages still builds with `SITE_URL=https://magicsword-io.github.io` and `BASE_PATH=/AI-Lens/`.

Rule, adapter, and telemetry counts are read from the repository at build time. `npm run build` also writes `public/llms.txt`, `public/llms-full.txt`, and `public/robots.txt` from that data. Do not edit those three files by hand.

Analytics load only when `PUBLIC_GTM_ID` is set to a container id such as `GTM-XXXX`. Nothing is sent when the variable is unset. Do not commit an id.

Use Node 24 or later from this directory:

```sh
npm ci
npm run check
npm run build
npm test
npm run dev
```

With the default base, open `http://localhost:4321/`. `npm run preview` serves the built output. Generated `dist/`, `.astro/`, and `node_modules/` are ignored.

The Website workflow checks the site, runs the same tests, and uploads a Pages artifact. Deployment is skipped for pull requests and while the repository is private. The Vercel project root is this directory. `vercel.json` redirects `www.aiagentguardrails.io` to the apex.

`public/share.png` is the 1200×630 share image. Regenerate it with `python3 scripts/build-share-image.py` when Pillow and Inter are available.

Download cards use the version and platform assets in `src/data/project.ts`. Update that release data together with the published ZIPs and `SHA256SUMS`. The executable and engine filenames retain `agent-lens` for compatibility.

Brand reference: [LOLSkills](https://github.com/magicsword-io/lolskills). `public/magicsword-logo.svg` is the MagicSword brand asset reused from that repository. Project code is Apache-2.0. MagicSword branding remains its owner's identity.
