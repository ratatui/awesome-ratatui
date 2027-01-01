# awesome.ratatui.rs

The site for Awesome Ratatui, built with [Astro](https://astro.build) from the same data as the
README:

- `../data/entries/*.toml` and `../data/sections.toml`: the list.
- The home page shows the six latest projects added to `data/entries/` in the checkout's Git
  history. A shallow checkout fetches the missing history from `origin` during the build.
- `stats.json` on the `stats` branch: stars, activity, releases and websites, refreshed weekly by
  `.github/workflows/stats.yml`. A local `../data/stats.json` (from `cargo run --bin stats`) is used
  instead when it exists.
- `../data/screenshots/*.webp`: screenshots, stored with Git LFS. `scripts/screenshots.mjs` copies
  them into `.screenshots/` before each build, downloading any that are still LFS pointers.

## Development

```sh
pnpm install
pnpm dev      # http://localhost:4321
pnpm build    # into dist/
pnpm preview
```

## Deployment

Cloudflare Workers Builds deploys the site, as for [ratatui.rs](https://github.com/ratatui/ratatui-website):

- Root directory: `site`
- Build command: `pnpm build`
- Deploy command: `npx wrangler deploy`

The build needs no secrets: stats and screenshots come from public URLs.

The weekly stats run doesn't push to main, so it rebuilds the site through a
[Deploy Hook](https://developers.cloudflare.com/workers/ci-cd/builds/deploy-hooks/). Create one for
the `main` branch under the Worker's Settings > Builds > Deploy Hooks, and store its URL as the
`SITE_BUILD_HOOK` secret in this repository. Anyone with the URL can start a build, so keep it secret.
