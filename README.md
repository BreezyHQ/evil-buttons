<div align="center">

<h1>Evil Buttons</h1>

<h3>Animated buttons, built with an evil touch.</h3>

<p>A <a href="https://github.com/breezyhq">BreezyLabs</a> project.</p>

<p>
Playful, highly animated button components for shadcn/ui and GPUI: buttons that dodge the cursor,
tear like movie tickets, burn to ash and detonate on a slide. Installed with the shadcn CLI or <code>cargo add</code>, owned by you.
</p>

<p>
<a href="https://www.evilbuttons.com"><strong>Browse the buttons&nbsp;→</strong></a> &nbsp;·&nbsp;
<a href="https://www.evilbuttons.com/docs">Docs</a> &nbsp;·&nbsp;
<a href="https://www.evilbuttons.com/docs/gpui">GPUI</a> &nbsp;·&nbsp;
<a href="./CONTRIBUTING.md">Contributing</a>
</p>

<p>
<a href="./LICENSE"><picture><source media="(prefers-color-scheme: dark)" srcset="https://shieldcn.dev/github/license/breezyhq/evil-buttons.svg?mode=dark" /><img alt="Apache-2.0 License" src="https://shieldcn.dev/github/license/breezyhq/evil-buttons.svg?mode=light" /></picture></a>
<a href="https://github.com/breezyhq/evil-buttons/stargazers"><picture><source media="(prefers-color-scheme: dark)" srcset="https://shieldcn.dev/github/stars/breezyhq/evil-buttons.svg?mode=dark" /><img alt="GitHub stars" src="https://shieldcn.dev/github/stars/breezyhq/evil-buttons.svg?mode=light" /></picture></a>
<a href="https://www.evilbuttons.com/docs"><picture><source media="(prefers-color-scheme: dark)" srcset="https://shieldcn.dev/badge/shadcn-%40evilbuttons.svg?logo=shadcnui&mode=dark" /><img alt="shadcn registry: @evilbuttons" src="https://shieldcn.dev/badge/shadcn-%40evilbuttons.svg?logo=shadcnui&mode=light" /></picture></a>
<a href="https://crates.io/crates/evilbuttons"><picture><source media="(prefers-color-scheme: dark)" srcset="https://shieldcn.dev/crates/v/evilbuttons.svg?logo=rust&mode=dark" /><img alt="crates.io version" src="https://shieldcn.dev/crates/v/evilbuttons.svg?logo=rust&mode=light" /></picture></a>
</p>

<img width="1602" height="1012" alt="Evil Buttons: animated buttons for shadcn/ui and GPUI" src="https://github.com/user-attachments/assets/b52dd701-43e3-417f-a239-1dca3daa44c3" />


</div>

## Quickstart

```bash
npx shadcn@latest add @evilbuttons/shiny-button
```

`@evilbuttons` is in the shadcn registry directory, so the CLI resolves it with no `registries`
entry to add first. The source lands in `components/evil-buttons/` along with anything it depends on.

```tsx
import ShinyButton from "@/components/evil-buttons/shiny-button";

export function ButtonDemo() {
  return <ShinyButton onClick={() => console.log("Shiny")}>Launch</ShinyButton>;
}
```

Every button has a live preview, props table and usage example at [evilbuttons.com/docs](https://www.evilbuttons.com/docs).

## Buttons

51 buttons, each one a single `npx shadcn@latest add @evilbuttons/<name>` away.

| Group | Buttons |
| --- | --- |
| **Interactive** | [`cooldown-button`](https://www.evilbuttons.com/docs/cooldown-button) [`doubt-button`](https://www.evilbuttons.com/docs/doubt-button) [`hold-button`](https://www.evilbuttons.com/docs/hold-button) [`morph-status-button`](https://www.evilbuttons.com/docs/morph-status-button) [`reveal-button`](https://www.evilbuttons.com/docs/reveal-button) [`slide-to-detonate`](https://www.evilbuttons.com/docs/slide-to-detonate) [`star-thief-button`](https://www.evilbuttons.com/docs/star-thief-button) [`tamper-seal-button`](https://www.evilbuttons.com/docs/tamper-seal-button) |
| **Real world** | [`add-to-cart-button`](https://www.evilbuttons.com/docs/add-to-cart-button) [`clap-button`](https://www.evilbuttons.com/docs/clap-button) [`cookie-button`](https://www.evilbuttons.com/docs/cookie-button) [`get-button`](https://www.evilbuttons.com/docs/get-button) [`heart-button`](https://www.evilbuttons.com/docs/heart-button) [`like-button`](https://www.evilbuttons.com/docs/like-button) [`send-button`](https://www.evilbuttons.com/docs/send-button) [`skip-ad-button`](https://www.evilbuttons.com/docs/skip-ad-button) [`subscribe-button`](https://www.evilbuttons.com/docs/subscribe-button) [`upvote-button`](https://www.evilbuttons.com/docs/upvote-button) |
| **Mischief** | [`demonic-button`](https://www.evilbuttons.com/docs/demonic-button) [`mimic-button`](https://www.evilbuttons.com/docs/mimic-button) [`possessed-button`](https://www.evilbuttons.com/docs/possessed-button) [`sticky`](https://www.evilbuttons.com/docs/sticky-button) [`thruster-button`](https://www.evilbuttons.com/docs/thruster-button) [`troll-button`](https://www.evilbuttons.com/docs/troll-button) [`voodoo-button`](https://www.evilbuttons.com/docs/voodoo-button) |
| **Effects** | [`ash-burst-button`](https://www.evilbuttons.com/docs/ash-burst-button) [`black-hole-button`](https://www.evilbuttons.com/docs/black-hole-button) [`chrome-button`](https://www.evilbuttons.com/docs/chrome-button) [`confetti-button`](https://www.evilbuttons.com/docs/confetti-button) [`dither-button`](https://www.evilbuttons.com/docs/dither-button) [`evil-eye-button`](https://www.evilbuttons.com/docs/evil-eye-button) [`frame-button`](https://www.evilbuttons.com/docs/frame-button) [`glitch-button`](https://www.evilbuttons.com/docs/glitch-button) [`highlight-button`](https://www.evilbuttons.com/docs/highlight-button) [`minecraft-button`](https://www.evilbuttons.com/docs/minecraft-button) |
| **Styles** | [`3d-button`](https://www.evilbuttons.com/docs/3d-button) [`aqua-button`](https://www.evilbuttons.com/docs/aqua-button) [`brutal-button`](https://www.evilbuttons.com/docs/brutal-button) [`flip-dot-button`](https://www.evilbuttons.com/docs/flip-dot-button) [`holo-button`](https://www.evilbuttons.com/docs/holo-button) [`minimal`](https://www.evilbuttons.com/docs/minimal-button) [`movie-pass`](https://www.evilbuttons.com/docs/movie-pass) [`neon-button`](https://www.evilbuttons.com/docs/neon-button) [`ransom-button`](https://www.evilbuttons.com/docs/ransom-button) [`retro-button`](https://www.evilbuttons.com/docs/retro-button) [`shiny-button`](https://www.evilbuttons.com/docs/shiny-button) [`slime-button`](https://www.evilbuttons.com/docs/slime-button) |
| **Utility** | [`click-powerup`](https://www.evilbuttons.com/docs/click-power-up) [`command-button`](https://www.evilbuttons.com/docs/command-button) [`copy-button`](https://www.evilbuttons.com/docs/copy-button) [`realistic-switch`](https://www.evilbuttons.com/docs/realistic-switch) |

## Why Evil Buttons

**Buttons with a personality.** A button that runs from the cursor until it gets tired, one that
asks if you're sure, one you have to slide to detonate. Small moments that make a product memorable.

**shadcn/ui native.** Every button installs with the shadcn CLI, uses `cn` from `@/lib/utils`,
forwards native `button` props and refs, and follows your light and dark theme.

**Built to be used, not just watched.** Real `<button>` elements, visible focus states, and
heavy motion that steps aside under `prefers-reduced-motion`.

**You own it.** The files are copied into your project. Edit anything, no `evil-buttons` package to keep updated, no black box.

## Use it with an AI agent

- [`llms.txt`](https://www.evilbuttons.com/llms.txt) lists every button with its description and docs link.
- Every docs page is also served as Markdown: swap `/docs/` for `/raw/` in its URL.
- The [registry index](https://www.evilbuttons.com/r/index.json) is machine-readable for agents and tools.

## GPUI

All the buttons are also ported to [GPUI](https://gpui.rs), Zed's Rust UI framework, in [`gpui/`](gpui).
Docs: [evilbuttons.com/docs/gpui](https://www.evilbuttons.com/docs/gpui).

```sh
cargo add evilbuttons
```

## Contributing

New buttons are welcome. Read [CONTRIBUTING.md](./CONTRIBUTING.md) for the button and docs checklists, then run:

```bash
pnpm install
pnpm dev
```

## Sponsors

<p align="center">Evil Buttons is free and open source. These sponsors keep the buttons coming.</p>

<br />

<!-- sponsors:start -->
<table align="center">
  <tbody>
    <!-- Mythic -->
    <tr>
      <td colspan="6" width="850" height="140" align="center"><a href="https://x.com/radiumcoders"><sub>Your logo here</sub></a></td>
    </tr>
    <!-- Legendary -->
    <tr>
      <td colspan="3" width="425" height="110" align="center"><a href="https://x.com/radiumcoders"><sub>Your logo here</sub></a></td>
      <td colspan="3" width="425" height="110" align="center"><a href="https://x.com/radiumcoders"><sub>Your logo here</sub></a></td>
    </tr>
    <!-- Sponsors -->
    <tr>
      <td colspan="2" width="283" height="90" align="center"><a href="https://www.shadcn-labs.com/?utm_source=evilbuttons&utm_medium=referral&utm_campaign=backed_by"><picture><source media="(prefers-color-scheme: dark)" srcset="assets/sponsors/shadcn-labs-light.svg" /><img src="assets/sponsors/shadcn-labs-dark.svg" alt="Shadcn Labs" height="22" align="middle" /></picture></a></td>
      <td colspan="2" width="283" height="90" align="center"><a href="https://x.com/radiumcoders"><sub>Your logo here</sub></a></td>
      <td colspan="2" width="283" height="90" align="center"><a href="https://x.com/radiumcoders"><sub>Your logo here</sub></a></td>
    </tr>
  </tbody>
</table>
<!-- sponsors:end -->

<br />

<p align="center"><a href="https://www.evilbuttons.com">Become a sponsor</a> to get your logo on the landing page, in the docs and here.</p>

## License

[Apache-2.0](./LICENSE)
