"use client";

import { useEffect, useRef, useState, useSyncExternalStore } from "react";
import { useAppTheme } from "@/hooks/use-app-theme";
import { cn } from "@/lib/utils";

type GpuiPreviewProps = {
  demo: string;
  variant?: string;
  className?: string;
  /** Load immediately instead of when scrolled near. */
  eager?: boolean;
  /** Live prop values from the docs Props panel, posted into the demo. */
  props?: Record<string, unknown>;
};

const noop = () => () => {};

/** DialKit folders (e.g. `colors: { color1 }`) become dotted keys (`colors.color1`). */
function flatten(props: Record<string, unknown>, prefix = ""): Record<string, unknown> {
  const out: Record<string, unknown> = {};
  for (const [key, value] of Object.entries(props)) {
    const name = prefix ? `${prefix}.${key}` : key;
    if (value && typeof value === "object" && !Array.isArray(value)) {
      Object.assign(out, flatten(value as Record<string, unknown>, name));
    } else {
      out[name] = value;
    }
  }
  return out;
}

/**
 * A live demo: the real Rust component, compiled to WebAssembly and rendered by
 * GPUI's browser platform. GPUI owns one canvas per document, so each demo is
 * its own iframe; the wasm bundle is shared through the HTTP cache.
 */
export function GpuiPreview({ demo, variant = "default", className, eager, props }: GpuiPreviewProps) {
  const theme = useAppTheme();
  // Wait for the client so the iframe loads once, in the right theme.
  const mounted = useSyncExternalStore(noop, () => true, () => false);
  const frame = useRef<HTMLIFrameElement>(null);
  const [readySrc, setReadySrc] = useState<string | null>(null);
  const src = mounted ? `/demo/index.html?demo=${demo}&variant=${variant}&theme=${theme}` : null;
  const ready = src !== null && readySrc === src;

  // Post the panel's values whenever they change, and again once the demo is up.
  const propsJson = props ? JSON.stringify(flatten(props)) : null;
  useEffect(() => {
    if (!ready || propsJson === null) return;
    frame.current?.contentWindow?.postMessage(
      { type: "evil-buttons-gpui:props", props: JSON.parse(propsJson) },
      "*",
    );
  }, [ready, propsJson]);

  useEffect(() => {
    function onMessage(event: MessageEvent) {
      if (event.source === frame.current?.contentWindow && event.data?.type === "evil-buttons-gpui:ready") {
        setReadySrc(frame.current?.getAttribute("src") ?? null);
      }
    }
    window.addEventListener("message", onMessage);
    return () => window.removeEventListener("message", onMessage);
  }, []);

  return (
    <div className={cn("relative h-84 w-full", className)}>
      {src ? (
        <iframe
          ref={frame}
          key={src}
          src={src}
          title={`${demo} live GPUI demo`}
          loading={eager ? "eager" : "lazy"}
          className={cn(
            "absolute inset-0 size-full border-0 transition-opacity duration-300",
            ready ? "opacity-100" : "opacity-0",
          )}
        />
      ) : null}
      <div
        aria-hidden={ready}
        className={cn(
          "pointer-events-none absolute inset-0 flex items-center justify-center transition-opacity duration-300",
          ready ? "opacity-0" : "opacity-100",
        )}
      >
        <span className="flex items-center gap-2 font-mono text-[10px] tracking-[0.18em] text-muted-foreground uppercase">
          <span className="size-1.5 animate-pulse rounded-full bg-brand" />
          Loading GPUI
        </span>
      </div>
    </div>
  );
}
