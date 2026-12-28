"use client";

import { type ReactNode, useCallback, useRef } from "react";
import { DialFrame, getLoadedDialKit, loadDialKit, useLoaded } from "@/components/dial-frame";
import { DEFAULT_PANEL_HEIGHT, reactPanelHeights } from "@/components/dial-panel-heights";
import { DocsFrame } from "@/components/docs-frame";
import {
  ButtonPreview,
  hasDialPreview,
  isPreviewLoaded,
  preloadPreview,
} from "@/components/landing/previews";
import {
  LivePropsProvider,
  toJsx,
} from "@/components/landing/previews/live-props";
import { useAppTheme } from "@/hooks/use-app-theme";

export type LiveSource = {
  registryName: string;
  installCommand: string;
  /** The component import from the page's Usage snippet. */
  importLine: string;
  docsUrl: string;
};

type LivePreviewProps = {
  source: LiveSource;
  /** The button as written in the page, shown when it has no dial-backed preview. */
  fallback: ReactNode;
};

function componentName(importLine: string) {
  return importLine.match(/^import\s+(?:\{\s*)?(\w+)/)?.[1] ?? "Button";
}

function buildPrompt(source: LiveSource, props: Record<string, unknown>) {
  const name = componentName(source.importLine);

  return `Add the Evil Buttons ${name} component to this project, configured exactly as below.

1. Install it with the shadcn CLI:

${source.installCommand}

2. Import it where it is needed:

${source.importLine}

3. Render it with these props:

${toJsx(name, props)}

Keep every prop value as listed. Wire any event callbacks (onClick, onConfirm, and so on) to the real action at the call site. Docs: ${source.docsUrl}
`;
}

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
      panelHeight={reactPanelHeights[source.registryName] ?? DEFAULT_PANEL_HEIGHT}
      getPrompt={() => buildPrompt(source, propsRef.current)}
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
