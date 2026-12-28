"use client";

import { type ReactNode, useCallback, useRef } from "react";
import { DialFrame, getLoadedDialKit, loadDialKit, useLoaded } from "@/components/dial-frame";
import { DEFAULT_PANEL_HEIGHT, panelHeights } from "@/components/dial-panel-heights";
import { DocsFrame } from "@/components/docs-frame";
import {
  ButtonPreview,
  hasDialPreview,
  isPreviewLoaded,
  preloadPreview,
} from "@/components/landing/previews";
import { LivePropsProvider } from "@/components/landing/previews/live-props";
import { useAppTheme } from "@/hooks/use-app-theme";

export type LiveSource = {
  registryName: string;
  /** What "Copy prompt" copies for the current prop values. */
  getPrompt: (props: Record<string, unknown>) => string;
};

type LivePreviewProps = {
  source: LiveSource;
  /** The button as written in the page, shown when it has no dial-backed preview. */
  fallback: ReactNode;
};

function getLoadedDials(registryName: string) {
  return isPreviewLoaded(registryName, true) ? getLoadedDialKit() : null;
}

async function loadDials(registryName: string) {
  const [kit] = await Promise.all([loadDialKit(), preloadPreview(registryName, true)]);
  return kit;
}

/** Docs preview wired to DialKit, which arrives after the page does. */
export function LivePreview({ source, fallback }: LivePreviewProps) {
  if (!hasDialPreview(source.registryName)) {
    return (
      <DocsFrame innerClassName="button-stage flex min-h-104 items-center justify-center px-6 py-10">
        {fallback}
      </DocsFrame>
    );
  }

  return <DialedPreview key={source.registryName} source={source} />;
}

/**
 * The live button remounts on theme change so theme-aware defaults (colors)
 * reset to the matching palette.
 */
function DialedPreview({ source }: { source: LiveSource }) {
  const theme = useAppTheme();
  const kit = useLoaded(source.registryName, getLoadedDials, loadDials);
  const propsRef = useRef<Record<string, unknown>>({});

  const report = useCallback((props: Record<string, unknown>) => {
    propsRef.current = props;
  }, []);

  return (
    <DialFrame
      kit={kit}
      panelHeight={panelHeights[source.registryName] ?? DEFAULT_PANEL_HEIGHT}
      getPrompt={() => source.getPrompt(propsRef.current)}
    >
      <div className="button-stage relative flex min-h-104 items-center justify-center px-6 py-10">
        {kit ? (
          <LivePropsProvider key={theme} value={report}>
            <ButtonPreview registryName={source.registryName} dial />
          </LivePropsProvider>
        ) : (
          // The same button with the dials' defaults; the docs loader has it ready.
          <ButtonPreview registryName={source.registryName} />
        )}
      </div>
    </DialFrame>
  );
}
