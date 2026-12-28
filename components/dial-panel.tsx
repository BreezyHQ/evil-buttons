"use client";

import { type DialConfig, DialRoot, DialStore, useDialKit } from "dialkit";
import "dialkit/styles.css";
import { useEffect, useLayoutEffect } from "react";
import type { AppTheme } from "@/hooks/use-app-theme";

/** The dialkit half of the docs' live previews. dial-frame.tsx loads it on demand; don't import it directly. */
export function DialPanel({ theme, onReady }: { theme: AppTheme; onReady: () => void }) {
  // DialRoot renders its controls from an effect of its own, which runs before this one.
  useEffect(onReady, [onReady]);
  return <DialRoot mode="inline" theme={theme} productionEnabled />;
}

type DialValuesProps = {
  name: string;
  id: string;
  config: DialConfig;
  onChange: (values: Record<string, unknown>) => void;
};

/** Registers a panel's controls and reports their values, for previews that aren't React buttons. */
export function DialValues({ name, id, config, onChange }: DialValuesProps) {
  const values = useDialKit(name, config, { id }) as Record<string, unknown>;
  useLayoutEffect(() => onChange(values), [values, onChange]);
  return null;
}

export function resetDials() {
  for (const panel of DialStore.getPanels("panel")) {
    DialStore.resetValues(panel.id);
  }
}
