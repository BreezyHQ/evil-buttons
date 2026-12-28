"use client";

import { ArrowCounterClockwise, Check, Copy } from "@phosphor-icons/react";
import { type ReactNode, useCallback, useEffect, useRef, useState } from "react";
import { DocsFrame } from "@/components/docs-frame";
import { useAppTheme } from "@/hooks/use-app-theme";
import { cn } from "@/lib/utils";

export type DialKit = typeof import("@/components/dial-panel");

let dialKit: DialKit | null = null;

export function getLoadedDialKit() {
  return dialKit;
}

/** dialkit and its styles, in a chunk of their own. */
export async function loadDialKit() {
  return (dialKit ??= await import("@/components/dial-panel"));
}

/**
 * Null until `load` has run after mount, so the server and the first client
 * render agree. `peek` returns what an earlier page already loaded, to skip
 * the wait. Both should be defined outside the component.
 */
export function useLoaded<T extends object>(
  key: string,
  peek: (key: string) => T | null,
  load: (key: string) => Promise<T>,
) {
  const [value, setValue] = useState(() => peek(key));

  useEffect(() => {
    if (value) return;
    let mounted = true;
    // If it can't be loaded the page keeps its plain preview.
    load(key).then(
      (result) => mounted && setValue(result),
      () => {},
    );
    return () => {
      mounted = false;
    };
  }, [key, load, value]);

  return value;
}

const toolbarButton =
  "inline-flex h-7 cursor-pointer items-center gap-1.5 px-2 text-xs font-medium text-muted-foreground transition-colors hover:bg-brand/10 hover:text-brand focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-brand/50";

/** The controls. Holds `height` open until they are in, then lets them size themselves. */
function PanelSlot({ kit, height }: { kit: DialKit | null; height: number }) {
  const theme = useAppTheme();
  const [ready, setReady] = useState(false);
  const onReady = useCallback(() => setReady(true), []);

  return (
    <div style={ready ? undefined : { minHeight: height }}>
      {kit ? <kit.DialPanel theme={theme} onReady={onReady} /> : null}
    </div>
  );
}

type DialFrameProps = {
  /** The preview, filling the top of the frame. */
  children: ReactNode;
  /** Null while dialkit is loading. */
  kit: DialKit | null;
  /** Height the controls will take, in px. */
  panelHeight: number;
  /** Text for the "Copy prompt" button. */
  getPrompt: () => string;
};

/**
 * Layout shared by the live previews: the button on top, its props as live
 * controls underneath, with reset and copy-as-agent-prompt actions.
 */
export function DialFrame({ children, kit, panelHeight, getPrompt }: DialFrameProps) {
  const theme = useAppTheme();
  const [copied, setCopied] = useState(false);
  const copiedTimeout = useRef<number | undefined>(undefined);

  const copyPrompt = async () => {
    try {
      await navigator.clipboard.writeText(getPrompt());
    } catch {
      return;
    }
    setCopied(true);
    window.clearTimeout(copiedTimeout.current);
    copiedTimeout.current = window.setTimeout(() => setCopied(false), 1500);
  };

  return (
    <DocsFrame innerClassName="flex flex-col">
      {children}
      <div className="border-t border-border">
        <div className="flex items-center justify-between gap-3 px-4 pt-3">
          <p className="text-xs font-medium text-muted-foreground">Props</p>
          <div className="flex items-center gap-1">
            <button
              type="button"
              onClick={() => kit?.resetDials()}
              disabled={!kit}
              className={toolbarButton}
            >
              <ArrowCounterClockwise className="size-3.5" />
              Reset
            </button>
            <button
              type="button"
              onClick={copyPrompt}
              disabled={!kit}
              className={cn(toolbarButton, copied && "bg-brand/10 text-brand")}
              title="Copy a prompt with the install command and this config"
            >
              {copied ? (
                <Check className="size-3.5" />
              ) : (
                <Copy className="size-3.5" />
              )}
              {copied ? "Copied" : "Copy prompt"}
            </button>
          </div>
        </div>
        <PanelSlot key={theme} kit={kit} height={panelHeight} />
      </div>
    </DocsFrame>
  );
}
