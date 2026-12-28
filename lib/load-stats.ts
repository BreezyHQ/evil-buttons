import { createIsomorphicFn } from "@tanstack/react-start";
import { getStats, type SiteStats } from "@/lib/stats";

/**
 * Stats for a route loader. The server reads them while rendering the hourly
 * page; the browser, navigating from another page, gets the cached JSON. The
 * numbers are extras, so a page opens without them when that request fails.
 */
export const loadStats = createIsomorphicFn()
  .server(getStats)
  .client(async (): Promise<SiteStats> => {
    try {
      const response = await fetch("/api/stats");
      if (!response.ok) throw new Error(`/api/stats: ${response.status}`);
      return await response.json();
    } catch (error) {
      console.warn("Stats unavailable:", error);
      return { stars: null, pageViews: null, installsCopied: null, sources: [], mostCopied: [] };
    }
  });
