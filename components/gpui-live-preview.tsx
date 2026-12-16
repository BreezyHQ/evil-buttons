"use client";

import { ArrowCounterClockwise, Check, Copy } from "@phosphor-icons/react";
import { DialRoot, DialStore, useDialKit } from "dialkit";
import "dialkit/styles.css";
import { useRef, useState } from "react";
import { CARGO_ADD } from "@/components/cli-block";
import { DocsFrame } from "@/components/docs-frame";
import { type GpuiDial, gpuiDials } from "@/components/gpui-dials";
import { GpuiPreview } from "@/components/gpui-preview";
import { useAppTheme } from "@/hooks/use-app-theme";
import { absoluteUrl } from "@/lib/seo";
import { cn } from "@/lib/utils";

const toolbarButton =
  "inline-flex h-7 cursor-pointer items-center gap-1.5 rounded-md px-2 text-xs font-medium text-muted-foreground transition-colors hover:bg-brand/10 hover:text-brand focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-brand/50";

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

/** The demo plus its DialKit panel; the panel's values are posted into the GPUI iframe. */
function DialedPreview({ slug, dial, onProps }: { slug: string; dial: GpuiDial; onProps: (p: Record<string, unknown>) => void }) {
  const isDark = useAppTheme() === "dark";
  const config = typeof dial.config === "function" ? dial.config(isDark) : dial.config;
  const props = useDialKit(dial.name, config, { id: dial.id }) as Record<string, unknown>;
  onProps(props);
  return <GpuiPreview demo={slug} props={props} className="absolute inset-0 h-auto" eager />;
}

/**
 * Same layout as evilbuttons.com's live preview: the button on top, its props
 * as live DialKit controls underneath, with reset and copy-as-agent-prompt.
 */
export function GpuiLivePreview({ slug }: { slug: string }) {
  const theme = useAppTheme();
  const dial = gpuiDials[slug];
  const propsRef = useRef<Record<string, unknown>>({});
  const [copied, setCopied] = useState(false);
  const copiedTimeout = useRef<number | undefined>(undefined);

  if (!dial) {
    return (
      <DocsFrame innerClassName="relative min-h-104">
        <GpuiPreview demo={slug} className="absolute inset-0 h-auto" eager />
      </DocsFrame>
    );
  }

  const reset = () => {
    for (const panel of DialStore.getPanels("panel")) DialStore.resetValues(panel.id);
  };

  const copyPrompt = async () => {
    try {
      await navigator.clipboard.writeText(buildPrompt(slug, dial.name, propsRef.current));
    } catch {
      return;
    }
    setCopied(true);
    window.clearTimeout(copiedTimeout.current);
    copiedTimeout.current = window.setTimeout(() => setCopied(false), 1500);
  };

  return (
    <DocsFrame key={theme} innerClassName="flex flex-col">
      <div className="relative min-h-104">
        <DialedPreview slug={slug} dial={dial} onProps={(p) => (propsRef.current = p)} />
      </div>
      <div className="border-t border-border">
        <div className="flex items-center justify-between gap-3 px-4 pt-3">
          <p className="text-xs font-medium text-muted-foreground">Props</p>
          <div className="flex items-center gap-1">
            <button type="button" onClick={reset} className={toolbarButton}>
              <ArrowCounterClockwise className="size-3.5" />
              Reset
            </button>
            <button
              type="button"
              onClick={copyPrompt}
              className={cn(toolbarButton, copied && "bg-brand/10 text-brand")}
              title="Copy a prompt with the install command and this config"
            >
              {copied ? <Check className="size-3.5" /> : <Copy className="size-3.5" />}
              {copied ? "Copied" : "Copy prompt"}
            </button>
          </div>
        </div>
        <DialRoot mode="inline" theme={theme} productionEnabled />
      </div>
    </DocsFrame>
  );
}
