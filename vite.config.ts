import { readdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import tailwindcss from "@tailwindcss/vite";
import { tanstackStart } from "@tanstack/react-start/plugin/vite";
import viteReact from "@vitejs/plugin-react";
import fumadocsMdx from "fumadocs-mdx/vite";
import { nitro } from "nitro/vite";
import { defineConfig, runnerImport } from "vite";
import * as mdxConfig from "./source.config.ts";

const root = import.meta.dirname.replaceAll("\\", "/");

const SITE_URL = (
  process.env.SITE_URL ??
  process.env.NEXT_PUBLIC_SITE_URL ??
  "https://www.evilbuttons.com"
).replace(/\/$/, "");

const docs = readdirSync("content/docs", { recursive: true, encoding: "utf8" })
  .filter((file) => file.endsWith(".mdx"))
  .map((file) => file.replaceAll("\\", "/").replace(/\.mdx$/, ""));

// Everything is written to disk at build time except the pages in ISR below.
const staticPaths = [
  "/docs",
  "/docs/gpui",
  ...docs.flatMap((slug) => [`/docs/${slug}`, `/raw/${slug}`]),
  "/drop",
  "/manifest.webmanifest",
  "/robots.txt",
  "/sitemap.xml",
];

// The only routes that run a function: their stats refresh once an hour. An
// empty allowQuery keeps `?utm_source=…` on the one cached copy.
const hourly = { isr: { expiration: 60 * 60, allowQuery: [] } };

const immutable = { headers: { "cache-control": "public, max-age=31536000, immutable" } };
const daily = { headers: { "cache-control": "public, max-age=86400" } };

/** gpui.evilbuttons.com was its own site; its docs now live under /docs/gpui. */
const gpuiHostRedirects = [
  ["^/(?:docs/?)?$", "/docs/gpui"],
  ["^/docs/([^/]+)/?$", "/docs/gpui/$1"],
  ["^/(.*)$", "/$1"],
].map(([src, path]) => ({
  src,
  has: [{ type: "host" as const, value: "gpui.evilbuttons.com" }],
  status: 308,
  headers: { Location: `https://www.evilbuttons.com${path}` },
}));

/**
 * Answers unknown urls with the prerendered 404.html instead of a function
 * call. Nitro's own `vercel.staticNotFound` needs the file while it writes the
 * routes, and Start only prerenders after that.
 */
function serveStatic404(outputDir: string) {
  const file = join(outputDir, "config.json");
  const config = JSON.parse(readFileSync(file, "utf8"));
  const catchAll = config.routes.at(-1);
  if (catchAll?.dest !== "/__server") {
    throw new Error("Expected Nitro's catch-all to be the last Vercel route");
  }
  config.routes.splice(
    -1,
    1,
    // Not the year the files that do exist are cached for.
    { src: "/demo/assets/(.*)", status: 404, headers: { "cache-control": "no-store" } },
    {
      src: "/(.*)",
      status: 404,
      dest: "/404.html",
      // The rule for /raw/** has marked it as Markdown.
      headers: { "content-type": "text/html; charset=utf-8" },
    },
  );
  writeFileSync(file, JSON.stringify(config, null, 2));
}

/**
 * Fewer, longer-lived files: every request counts towards the Vercel bill, and
 * the packages change far less often than the site. Anything not matched here
 * is split by route as usual.
 */
const chunkGroups = [
  { name: "react", test: /node_modules[\\/](react|react-dom|scheduler|use-sync-external-store|@tanstack[\\/](?!(?:react-)?start)[^\\/]+|seroval|seroval-plugins)[\\/]|preload-helper/, priority: 3 },
  {
    name: "ui",
    test: /node_modules[\\/](motion|motion-dom|motion-utils|framer-motion|@ui-sdk|@phosphor-icons|clsx|class-variance-authority|tailwind-merge|@radix-ui[\\/]react-(?:slot|compose-refs))[\\/]/,
    priority: 2,
  },
  {
    // A button and its landing preview, a few lines that render it.
    name: (id: string) =>
      id
        .replaceAll("\\", "/")
        .match(/\/components\/(?:evil-buttons|landing\/previews\/static)\/([^/]+)\.tsx$/)?.[1],
    priority: 2,
  },
  {
    // The props panel, loaded after a docs page is up.
    name: "dialkit",
    test: /node_modules[\\/]dialkit[\\/]|components[\\/]dial-panel\.tsx$/,
    priority: 2,
  },
  {
    // Everything a docs page needs besides its own content.
    name: "docs",
    test: /[\\/](app[\\/]routes[\\/]docs[\\/].*tsr-split|lib[\\/]docs|content[\\/]docs[\\/].*only=frontmatter|components[\\/](docs-(?!frame)|page-toc|framework-switch|counterpart-chip|mdx|preview-card|live-preview|gpui-|dial-frame|dial-panel-heights|ui[\\/](command|sheet|input|textarea)))|node_modules[\\/](cmdk|@floating-ui|@radix-ui[\\/]react-(collection|direction|dropdown-menu|menu|popper|roving-focus|use-is-hydrated|use-size))[\\/]/,
    priority: 1,
  },
  {
    // The sponsor dialog on the home page, the search and mobile menu in the docs.
    name: "dialog",
    test: /node_modules[\\/](@radix-ui|aria-hidden|get-nonce|react-remove-scroll|react-remove-scroll-bar|react-style-singleton|tslib|use-callback-ref|use-sidecar)[\\/]|components[\\/]ui[\\/]dialog\.tsx$/,
    priority: 0,
  },
  {
    // Small modules most pages use.
    name: "site",
    test: /[\\/](hooks[\\/][\w-]+|lib[\\/](framework|navigation|seo|theme-preference|tracwell|utils|load-stats)|assets[\\/](?:img[\\/]logo[^/]*|icons[\\/]index)|components[\\/](cli-block|copy-button|docs-frame|link|shadcn-labs|theme-provider|theme-toggle|tracwell-card|ui[\\/]button|landing[\\/](deferred-mount|hero-shader|showcase|showcase-preload|previews[\\/](index|live-props|shared|theme))))\.(ts|tsx|webp\S*)$/,
    priority: 1,
  },
];

const alias = [
  { find: /^@\//, replacement: `${root}/` },
  // See lib/next-link.ts.
  { find: "next/link", replacement: `${root}/lib/next-link.ts` },
];
const siteUrl = { "import.meta.env.SITE_URL": JSON.stringify(SITE_URL) };

/** The stats as of this build, shown when GitHub or Tracwell can't be reached later. */
async function readBuildStats() {
  const { module } = await runnerImport<typeof import("./lib/stats.ts")>(`${root}/lib/stats.ts`, {
    configFile: false,
    resolve: { alias },
    define: { ...siteUrl, "import.meta.env.BUILD_STATS": "null" },
  });
  return module.getStats();
}

export default defineConfig(async ({ command }) => ({
  define: {
    ...siteUrl,
    "import.meta.env.BUILD_STATS": JSON.stringify(
      command === "build" ? await readBuildStats() : null,
    ),
  },
  environments: {
    // CommonJS with named imports: the dev server has to convert it first.
    ssr: {
      resolve: { noExternal: ["matter-js"] },
      optimizeDeps: { include: ["matter-js"] },
    },
    client: {
      build: { rolldownOptions: { output: { codeSplitting: { groups: chunkGroups, includeDependenciesRecursively: false } } } },
    },
  },
  resolve: { alias },
  plugins: [
    {
      // Its stylesheet loads Geist Mono from Google; app/fonts.css has it already.
      name: "dialkit-without-google-fonts",
      enforce: "pre",
      transform: {
        filter: { id: /dialkit[\\/]dist[\\/]styles\.css/ },
        handler: (code: string) => code.replace(/@import url\([^)]*fonts\.googleapis[^)]*\);/, ""),
      },
    },
    tailwindcss(),
    fumadocsMdx(mdxConfig, { index: false }),
    tanstackStart({
      srcDirectory: "app",
      prerender: { enabled: true, autoStaticPathsDiscovery: false, crawlLinks: false },
      pages: [
        ...staticPaths.map((path) => ({ path })),
        { path: "/404", prerender: { outputPath: "/404.html" } },
      ],
      sitemap: { enabled: false },
    }),
    nitro({
      hooks: {
        compiled(nitro) {
          if (nitro.options.preset === "vercel") serveStatic404(nitro.options.output.dir);
        },
      },
      routeRules: {
        "/": hourly,
        "/stats": hourly,
        "/api/stats": hourly,
        // PillButton was replaced by RealisticSwitch before launch.
        "/docs/pill-button": { redirect: { to: "/docs/realistic-switch", status: 308 } },
        // The "part of Shadcn Labs" announcement page; they're a sponsor now.
        "/shadcn-labs": { redirect: { to: "/", status: 308 } },
        "/raw/**": { headers: { "content-type": "text/markdown; charset=utf-8" } },
        // Built by gpui/scripts/build-demo.sh with hashes in the names.
        "/demo/assets/**": immutable,
        "/favicon.ico": daily,
        "/icon.png": daily,
        "/apple-icon.png": daily,
        "/logo.png": daily,
      },
      vercel: {
        config: {
          version: 3,
          routes: [
            ...gpuiHostRedirects,
            { src: "^/(.+)/$", status: 308, headers: { Location: "/$1" } },
          ],
        },
      },
    }),
    viteReact(),
  ],
}));
