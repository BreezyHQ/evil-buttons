import type { ReactNode } from "react";
import {
  Asset,
  createRootRoute,
  HeadContent,
  Scripts,
  useRouterState,
  useTags,
} from "@tanstack/react-router";
import { Analytics } from "@vercel/analytics/react";
import { SpeedInsights } from "@vercel/speed-insights/react";
import { JsonLd } from "@/components/seo/json-ld";
import { RouteAnnouncer } from "@/components/route-announcer";
import { ThemeProvider } from "@/components/theme-provider";
import { TracwellAnalytics } from "@/components/tracwell-analytics";
import { preloadFonts } from "@/lib/fonts";
import {
  createOrganizationJsonLd,
  createSoftwareApplicationJsonLd,
  createWebSiteJsonLd,
  siteConfig,
  siteMeta,
} from "@/lib/seo";
import { THEME_STORAGE_KEY } from "@/lib/theme-preference";
import globalsCss from "../globals.css?url";

export const Route = createRootRoute({
  head: () => ({
    meta: siteMeta,
    links: [
      ...preloadFonts.map((href) => ({
        rel: "preload",
        href,
        as: "font",
        type: "font/woff2",
        crossOrigin: "anonymous" as const,
      })),
      { rel: "stylesheet", href: globalsCss },
      { rel: "author", href: siteConfig.author.url },
      { rel: "manifest", href: "/manifest.webmanifest" },
      { rel: "icon", href: "/favicon.ico", sizes: "48x48", type: "image/x-icon" },
      { rel: "icon", href: "/icon.png", sizes: "192x192", type: "image/png" },
      { rel: "apple-touch-icon", href: "/apple-icon.png", sizes: "180x180", type: "image/png" },
    ],
  }),
  shellComponent: RootDocument,
});

// Runs before paint so the persisted/system theme is applied without a flash of
// the wrong color scheme. Kept dependency-free and rendered as the first node in
// <body> so it executes during HTML parse, before the app content is painted.
const themeInitScript = `(function(){try{var t=localStorage.getItem(${JSON.stringify(
  THEME_STORAGE_KEY,
)});if(t!=="light"&&t!=="dark"){t=window.matchMedia("(prefers-color-scheme: dark)").matches?"dark":"light";}document.documentElement.classList.toggle("dark",t==="dark");}catch(e){}})();`;

/** The head without its script preloads, for a page that runs no scripts. */
function StaticHeadContent() {
  return useTags()
    .filter((tag) => tag.attrs?.rel !== "modulepreload")
    .map((tag) => <Asset key={JSON.stringify(tag)} {...tag} />);
}

function RootDocument({ children }: { children: ReactNode }) {
  // 404.html is served at whatever url was asked for, so it stays plain HTML:
  // there's no route for the client to hydrate.
  const isStatic404 = useRouterState({ select: (state) => state.location.pathname === "/404" });
  // The pattern, e.g. `/docs/$`, so Speed Insights groups pages by route.
  const route = useRouterState({ select: (state) => state.matches.at(-1)?.fullPath });

  return (
    <html lang="en" suppressHydrationWarning className="h-full font-sans antialiased">
      <head>
        {isStatic404 ? <StaticHeadContent /> : <HeadContent />}
      </head>
      <body className="flex h-full flex-col overflow-hidden">
        <script dangerouslySetInnerHTML={{ __html: themeInitScript }} />
        <JsonLd
          data={[
            createWebSiteJsonLd(),
            createOrganizationJsonLd(),
            createSoftwareApplicationJsonLd(),
          ]}
        />
        <Analytics />
        <SpeedInsights route={route} />
        <TracwellAnalytics />
        {/*
          Toast provider intentionally omitted. Copy/async feedback is already
          inline on controls (e.g. CopyButton aria-label + icon swap). Mount
          Sonner only when a real cross-app async feedback need appears — do not
          add an unused toaster solely for audit score.
        */}
        <ThemeProvider>{children}</ThemeProvider>
        <RouteAnnouncer />
        {isStatic404 ? null : <Scripts />}
      </body>
    </html>
  );
}
