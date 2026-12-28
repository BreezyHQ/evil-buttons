interface ImportMetaEnv {
  /** Origin of the deployed site, without a trailing slash. Defined in vite.config.ts. */
  readonly SITE_URL: string;
  /** The stats when the site was built; null in development. */
  readonly BUILD_STATS: import("@/lib/stats").SiteStats | null;
}
