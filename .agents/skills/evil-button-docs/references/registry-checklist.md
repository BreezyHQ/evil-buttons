# Evil Buttons Registry Checklist

Use this checklist when debugging registry/docs mismatches.

- `components/evil-buttons/<file>.tsx` exists and exports the component shown in docs.
- `content/docs/<slug>.mdx` includes `<Cmd>@evilbuttons/<registry-name></Cmd>`.
- MDX previews use the `exportName` from `registry.components.json`; `lib/mdx-plugins.ts` adds the import.
- `scripts/build-registry.mjs` reads the component source before building items.
- The registry item includes `$schema`, `name`, `type: "registry:ui"`, `title`, `description`, `files`, and dependency fields when needed.
- `index.items` includes the same registry `name` and source file path.
- The builder writes `public/r/<registry-name>.json` and `public/r/index.json`.
- The GPUI version is complete (`npm run gpui:check`):
  - `gpui/crates/evilbuttons/src/<name>.rs` defines the button, and `lib.rs` declares and re-exports it.
  - `gpui/crates/gallery/src/demos/<name>.rs` uses the button and sets `slug: "<docSlug>"`; `demos/mod.rs` declares it and lists it in `ALL`.
  - `content/docs/gpui/<docSlug>.mdx` shows the React button in `<PreviewCard live>`.
- Run `npm run registry:build` before `npm run registry:test`.
