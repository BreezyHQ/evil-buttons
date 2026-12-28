import { useRouterState } from "@tanstack/react-router";

/** The current path without a trailing slash, e.g. `/docs/hold-button`. */
export function usePathname() {
  return useRouterState({
    select: (state) => state.location.pathname.replace(/(.)\/$/, "$1"),
  });
}
