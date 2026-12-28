"use client";

import { useState } from "react";
import { CARGO_ADD } from "@/components/cli-block";
import { DialFrame, type DialKit, loadDialKit, useLoaded } from "@/components/dial-frame";
import { DEFAULT_PANEL_HEIGHT, gpuiPanelHeights } from "@/components/dial-panel-heights";
import { DocsFrame } from "@/components/docs-frame";
import type { GpuiDial } from "@/components/gpui-dials";
import { GpuiPreview } from "@/components/gpui-preview";
import { useAppTheme } from "@/hooks/use-app-theme";
import { absoluteUrl } from "@/lib/seo";

const snake = (key: string) => key.replace(/[A-Z]/g, (c) => `_${c.toLowerCase()}`);

function buildPrompt(slug: string, name: string, props: Record<string, unknown>) {
  const lines = Object.entries(props)
    .filter(([, value]) => value !== undefined && typeof value !== "function")
    .map(([key, value]) => `- ${key} (.${snake(key)}(…)): ${JSON.stringify(value)}`);

  return `Add the Evil Buttons ${name} GPUI component to this Rust project, configured exactly as below.

1. Add the crate:

${CARGO_ADD}

2. Import it where it is needed:

use evilbuttons::${name};

3. Build it with these settings (each maps to the builder method in brackets; numbers that are times are milliseconds, so pass Duration::from_millis):

${lines.join("\n")}

Keep every value as listed. Wire any callbacks (on_click, on_confirm, and so on) to the real action at the call site. Docs: ${absoluteUrl(`/docs/gpui/${slug}`)}
`;
}

/** A demo's controls, or null for both when it has none. */
type Dials = { dial: GpuiDial; kit: DialKit } | { dial: null; kit: null };

const loadedDials: Record<string, Dials> = {};

function getLoadedDials(slug: string): Dials | null {
  return loadedDials[slug] ?? null;
}

async function loadDials(slug: string): Promise<Dials> {
  const { gpuiDials } = await import("@/components/gpui-dials");
  const dial = gpuiDials[slug];
  return (loadedDials[slug] = dial ? { dial, kit: await loadDialKit() } : { dial: null, kit: null });
}

/**
 * Same layout as evilbuttons.com's live preview: the button on top, its props
 * as live DialKit controls underneath, with reset and copy-as-agent-prompt.
 * The panel's values are posted into the GPUI iframe. Key it by `slug`.
 */
export function GpuiLivePreview({ slug }: { slug: string }) {
  const theme = useAppTheme();
  const dials = useLoaded(slug, getLoadedDials, loadDials);
  const [props, setProps] = useState<Record<string, unknown>>();
  // Until the dials are in, a known height is what says there will be some.
  const hasDial = dials ? dials.dial !== null : slug in gpuiPanelHeights;

  if (!hasDial) {
    return (
      <DocsFrame innerClassName="relative min-h-104">
        <GpuiPreview demo={slug} className="absolute inset-0 h-auto" eager />
      </DocsFrame>
    );
  }

  const config = dials?.dial?.config;

  return (
    <DialFrame
      kit={dials?.kit ?? null}
      panelHeight={gpuiPanelHeights[slug] ?? DEFAULT_PANEL_HEIGHT}
      getPrompt={() => (dials?.dial ? buildPrompt(slug, dials.dial.name, props ?? {}) : "")}
    >
      <div className="relative min-h-104">
        {/* Rendered the same before and after the dials load, so the iframe never reloads. */}
        <GpuiPreview demo={slug} props={props} className="absolute inset-0 h-auto" eager />
        {dials?.dial && config ? (
          <dials.kit.DialValues
            key={theme}
            name={dials.dial.name}
            id={dials.dial.id}
            config={typeof config === "function" ? config(theme === "dark") : config}
            onChange={setProps}
          />
        ) : null}
      </div>
    </DialFrame>
  );
}
