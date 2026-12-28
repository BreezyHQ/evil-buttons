export const siteConfig = {
  name: "Evil Buttons",
  shortName: "EvilButtons",
  tagline: "Animated button components for shadcn/ui and GPUI",
  description:
    "Interactive, animated button components for shadcn/ui (React, Tailwind CSS and Motion) and GPUI (Rust). Live previews, documented props and one-command installs. Open source.",
  /** Set in vite.config.ts; override with SITE_URL when building for another host. */
  url: import.meta.env.SITE_URL,
  locale: "en_US",
  github: "https://github.com/BreezyHQ/evil-buttons",
  /** The lab Evil Buttons belongs to. */
  org: { name: "BreezyLabs", url: "https://github.com/BreezyHQ" },
  /** The same buttons for GPUI, Zed's Rust UI framework. */
  gpui: "/docs/gpui",
  author: {
    name: "Radium Coders",
    url: "https://radiumcoders.com",
  },
  registryNamespace: "@evilbuttons",
  keywords: [
    "evil buttons",
    "shadcn ui",
    "shadcn registry",
    "react buttons",
    "animated buttons",
    "motion react",
    "framer motion components",
    "tailwind css components",
    "ui components",
    "react component library",
    "copy paste components",
    "interactive buttons",
    "gpui",
    "gpui components",
    "zed gpui",
    "rust ui components",
  ],
} as const;

export function getSiteUrl(): string {
  return siteConfig.url;
}

export function absoluteUrl(path = "/"): string {
  const normalized = path.startsWith("/") ? path : `/${path}`;
  return `${getSiteUrl()}${normalized}`;
}

const defaultTitle = `${siteConfig.name} — ${siteConfig.tagline}`;

/** Tags every page shares. The root route renders these once. */
export const siteMeta = [
  { charSet: "utf-8" },
  // Pages set their own; this is left for urls that match none.
  { title: `Page not found | ${siteConfig.name}` },
  { name: "viewport", content: "width=device-width, initial-scale=1" },
  { name: "application-name", content: siteConfig.shortName },
  { name: "author", content: siteConfig.author.name },
  { name: "keywords", content: siteConfig.keywords.join(",") },
  { name: "creator", content: siteConfig.author.name },
  { name: "publisher", content: siteConfig.author.name },
  { name: "category", content: "technology" },
  { name: "msapplication-TileColor", content: "#000000" },
  { name: "toolfolio-verify", content: "rT59iZESwGSukRrSAxuf3ljuBSFexdhh" },
];

type PageHeadInput = {
  /** Without the site name, which is appended. Omit for the home page. */
  title?: string;
  description?: string;
  path: string;
  type?: "website" | "article";
  index?: boolean;
};

/** A page's title, description, canonical url and social cards, for a route's `head`. */
export function createPageHead({
  title,
  description = siteConfig.description,
  path,
  type = "website",
  index = true,
}: PageHeadInput) {
  const fullTitle = title ? `${title} | ${siteConfig.name}` : defaultTitle;
  const url = path === "/" ? getSiteUrl() : absoluteUrl(path);
  const image = absoluteUrl("/og-image.png");

  return {
    meta: [
      { title: fullTitle },
      { name: "description", content: description },
      { name: "robots", content: index ? "index, follow" : "noindex, nofollow" },
      ...(index
        ? [
            {
              name: "googlebot",
              content:
                "index, follow, max-video-preview:-1, max-image-preview:large, max-snippet:-1",
            },
          ]
        : []),
      { property: "og:title", content: fullTitle },
      { property: "og:description", content: description },
      { property: "og:url", content: url },
      { property: "og:site_name", content: siteConfig.name },
      { property: "og:locale", content: siteConfig.locale },
      { property: "og:image", content: image },
      { property: "og:image:width", content: "1200" },
      { property: "og:image:height", content: "630" },
      { property: "og:image:alt", content: title ? fullTitle : siteConfig.name },
      { property: "og:type", content: type },
      { name: "twitter:card", content: "summary_large_image" },
      { name: "twitter:title", content: fullTitle },
      { name: "twitter:description", content: description },
      { name: "twitter:image", content: image },
    ],
    links: [{ rel: "canonical", href: url }],
  };
}

export function formatSegmentLabel(segment: string): string {
  if (segment === "gpui") return "GPUI";
  return segment
    .split("-")
    .map((part) => part.charAt(0).toUpperCase() + part.slice(1))
    .join(" ");
}

export function getDocsBreadcrumbs(url: string, title: string) {
  const segments = url.replace(/^\/docs\/?/, "").split("/").filter(Boolean);
  const items: { name: string; path: string }[] = [
    { name: siteConfig.name, path: "/docs" },
  ];

  let path = "/docs";
  for (let i = 0; i < segments.length - 1; i++) {
    path += `/${segments[i]}`;
    items.push({ name: formatSegmentLabel(segments[i]), path });
  }

  items.push({ name: title, path: url });
  return items;
}

export function createWebSiteJsonLd() {
  return {
    "@context": "https://schema.org",
    "@type": "WebSite",
    name: siteConfig.name,
    alternateName: siteConfig.shortName,
    url: getSiteUrl(),
    description: siteConfig.description,
    inLanguage: "en",
    publisher: {
      "@type": "Organization",
      name: siteConfig.author.name,
      url: siteConfig.author.url,
    },
  };
}

export function createOrganizationJsonLd() {
  return {
    "@context": "https://schema.org",
    "@type": "Organization",
    name: siteConfig.author.name,
    url: siteConfig.author.url,
    sameAs: [siteConfig.github],
  };
}

export function createSoftwareApplicationJsonLd() {
  return {
    "@context": "https://schema.org",
    "@type": "SoftwareApplication",
    name: siteConfig.name,
    applicationCategory: "DeveloperApplication",
    operatingSystem: "Web",
    description: siteConfig.description,
    url: absoluteUrl("/docs"),
    offers: {
      "@type": "Offer",
      price: "0",
      priceCurrency: "USD",
    },
    author: {
      "@type": "Organization",
      name: siteConfig.author.name,
      url: siteConfig.author.url,
    },
    codeRepository: siteConfig.github,
    programmingLanguage: ["TypeScript", "React"],
  };
}

export function createBreadcrumbJsonLd(
  crumbs: { name: string; path: string }[],
) {
  return {
    "@context": "https://schema.org",
    "@type": "BreadcrumbList",
    itemListElement: crumbs.map((crumb, index) => ({
      "@type": "ListItem",
      position: index + 1,
      name: crumb.name,
      item: absoluteUrl(crumb.path),
    })),
  };
}

export function createTechArticleJsonLd({
  title,
  description,
  path,
}: {
  title: string;
  description?: string;
  path: string;
}) {
  return {
    "@context": "https://schema.org",
    "@type": "TechArticle",
    headline: title,
    description: description ?? siteConfig.description,
    url: absoluteUrl(path),
    inLanguage: "en",
    isPartOf: {
      "@type": "WebSite",
      name: siteConfig.name,
      url: getSiteUrl(),
    },
    author: {
      "@type": "Organization",
      name: siteConfig.author.name,
      url: siteConfig.author.url,
    },
    publisher: {
      "@type": "Organization",
      name: siteConfig.author.name,
      url: siteConfig.author.url,
    },
    mainEntityOfPage: absoluteUrl(path),
  };
}
