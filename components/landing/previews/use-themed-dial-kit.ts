"use client";

import { useDialKit, type DialConfig, type UseDialOptions } from "dialkit";
import { useIsDarkMode } from "@/hooks/use-app-theme";

export function useThemedDialKit<T extends DialConfig>(
  name: string,
  getConfig: (isDark: boolean) => T,
  options?: UseDialOptions,
) {
  const isDark = useIsDarkMode();
  return useDialKit(name, getConfig(isDark), options);
}
