# Evil Buttons

TanStack Start on Vite, deployed to Vercel through Nitro.

- **Pages are static files.** Only `/`, `/stats` and `/api/stats` run a function, refreshed hourly. Keep it that way: every function call and extra request is billed. New pages go in `staticPaths` in `vite.config.ts`.
- **Docs pages** are MDX in `content/docs`. `lib/mdx-plugins.ts` imports the buttons each page uses, so never add a shared list of all buttons: it puts every button on every page.
- **`chunkGroups`** in `vite.config.ts` decides which modules share a file. A module in the `site` or `react` group must not import one from `docs`, or pages fail to start with a circular import.
- **`components/evil-buttons`** is the source people install. It must run in any React project, so no router imports there.
