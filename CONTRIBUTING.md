# Contributing to Evil Buttons

Thanks for helping make Evil Buttons better. Every new button should feel polished, install cleanly from the registry, and work across themes, screens, and input methods.

## New Button Requirements

Every new button must include:

- **Dark mode support:** The button must look intentional in both light and dark mode. Use `dark:` classes, CSS variables, or theme-aware colors instead of hard-coded light-only styles.
- **Responsive behavior:** The button must hold up on mobile and desktop. Text should not overflow, controls should not shift unexpectedly, and sizing should work with short and moderately long labels.
- **Accessible HTML:** Prefer a real `<button>` unless the component is explicitly link-based. Forward standard button props where reasonable, preserve focus states, and keep labels readable.
- **Motion safety:** Hover, press, and animation states should respect `motion-reduce` when animation is significant.
- **Documentation:** Add a matching MDX page in `content/docs/` with preview, install command, usage example, props table, notes, and registry details.
- **Registry support:** Add an entry to `registry.components.json` so `pnpm registry:build` generates its `public/r/<name>.json` file and updates `public/r/index.json`. Also register it in `components/mdx-custom-components.tsx` and the landing showcase (`components/landing/showcase.ts` plus a preview in `components/landing/previews/`); `pnpm registry:test` checks all of these.
- **GPUI version:** Every button also ships as a Rust button for [GPUI](https://gpui.rs), and CI fails without it. Add all three pieces:
  - The button in `gpui/crates/evilbuttons/src/<name>.rs`, declared and re-exported in `lib.rs`.
  - A gallery demo in `gpui/crates/gallery/src/demos/<name>.rs` whose `slug` is the button's `docSlug`, declared and listed in `ALL` in `demos/mod.rs`.
  - A docs page at `content/docs/gpui/<docSlug>.mdx` with `<GpuiPreview demo="<docSlug>" />`.
- **Dependencies declared:** Any runtime dependency must be listed in the registry item. Registry dependencies should be listed separately from npm dependencies.
- **Consistent imports:** Use the project alias and helpers already used in the repo, especially `cn` from `@/lib/utils` when composing classes.

## Component Checklist

Before opening a PR or merging a button, verify:

- The component lives in `components/evil-buttons/`.
- The component exports the public API shown in its docs.
- Light and dark themes both have readable contrast and complete hover, focus, and active states.
- The button works with custom `className` and does not require fixed page backgrounds to look correct.
- Layout stays stable with different labels, icon-only usage if supported, and small viewport widths.
- All forwarded props still work, including `disabled`, `type`, `onClick`, and `aria-*` attributes when applicable.
- No unrelated files or generated churn are included in the change.

## Documentation Checklist

Sections always go in this order: **Preview, Install, Usage, then Variants**, followed by Props and Good to know. That applies to React pages and GPUI pages (`content/docs/gpui/`) alike, and `pnpm registry:test` fails if a page breaks it.

Each docs page should include:

- Frontmatter `title` and `description`.
- A short explanation of what the button does.
- A preview using `<PreviewCard>`.
- An install command using `<Cmd>@evilbuttons/<registry-name></Cmd>`.
- A copy-ready usage example.
- A props table with defaults and clear descriptions.
- Notes for theme behavior, sizing, animation, or important implementation details.
- A registry section that names included files and dependencies.

## Verification

Run these checks before handing off:

```bash
pnpm registry:build
pnpm registry:test
pnpm gpui:check
pnpm lint
pnpm typecheck
pnpm build
```

For the GPUI version, also run these in `gpui/`:

```bash
cargo fmt --all --check
cargo clippy -p evilbuttons -- -D warnings
cargo test -p evilbuttons
```

Then build the browser demos from the repo root and check the new docs page. The setup it needs is listed at the top of `gpui/scripts/build-demo.sh`.

```bash
pnpm demo:build
```

CI runs the `pnpm` checks on every pull request. When `gpui/` changes, it also runs the cargo checks and compiles the demos.

If a command fails because of an existing unrelated issue, mention the exact file and error in your handoff. If `next build` needs network access for Google Fonts, rerun it in an environment where font fetching is available.

## Style Guidance

Keep buttons focused and reusable. Avoid one-off page assumptions, invisible focus states, hard-coded theme colors that break in dark mode, and oversized effects that make the button hard to use. A button can be weird, dramatic, or playful, but it should still be dependable.
