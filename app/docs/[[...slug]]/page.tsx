import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";
import type { Metadata } from "next";
import type { ComponentProps } from "react";
import { notFound } from "next/navigation";
import { CounterpartChip } from "@/components/counterpart-chip";
import { DocsPageActions } from "@/components/docs-page-actions";
import { DocsPager } from "@/components/docs-pager";
import { HeroShader } from "@/components/landing/hero-shader";
import { getMDXComponents } from "@/components/mdx";
import { PreviewCard } from "@/components/preview-card";
import { PageToc } from "@/components/page-toc";
import { BreezeUiCard } from "@/components/breeze-ui";
import { ShadcnLabsCard } from "@/components/shadcn-labs";
import { TracwellCard } from "@/components/tracwell-card";
import { JsonLd } from "@/components/seo/json-ld";
import { getPageMarkdown } from "@/lib/markdown";
import { DEFAULT_DOCS_SLUG } from "@/lib/docs-categories";
import { getPager } from "@/lib/docs-nav";
import { frameworkOf, GPUI_SEGMENT } from "@/lib/framework";
import { source } from "@/lib/source";
import {
  absoluteUrl,
  createBreadcrumbJsonLd,
  createDocsPageMetadata,
  createTechArticleJsonLd,
  getDocsBreadcrumbs,
  siteConfig,
} from "@/lib/seo";

type DocsPageProps = {
  params: Promise<{
    slug?: string[];
  }>;
};

export default async function DocsPage({ params }: DocsPageProps) {
  const resolved = await params;
  const page = getDocsPage(resolved.slug);

  if (!page) notFound();

  const MDX = page.data.body;
  const breadcrumbs = getDocsBreadcrumbs(page.url, page.data.title);

  const markdown = (await getPageMarkdown(page.slugs)) ?? "";
  const rawPath = `/raw/${page.slugs.join("/")}`;

  const registryName = getRegistryItemName(page.path);
  const hasRegistryItem =
    registryName !== null &&
    existsSync(join(process.cwd(), "public", "r", `${registryName}.json`));
  const v0Url =
    registryName !== null && hasRegistryItem
      ? `https://v0.dev/chat/api/open?url=${encodeURIComponent(
          absoluteUrl(`/r/${registryName}.json`),
        )}`
      : undefined;

  const importLine = getUsageImport(page.path);
  const liveSource =
    registryName !== null && hasRegistryItem && importLine !== null
      ? {
          registryName,
          installCommand: `npx shadcn@latest add ${absoluteUrl(`/r/${registryName}.json`)}`,
          importLine,
          docsUrl: absoluteUrl(page.url),
        }
      : undefined;

  const framework = frameworkOf(page.url);
  const { prev, next } = getPager(page.url);

  return (
    <div className="flex w-full">
      <div className="min-w-0 flex-1 px-6 pb-24 md:px-12">
        <JsonLd
          data={[
            createTechArticleJsonLd({
              title: page.data.title,
              description: page.data.description,
              path: page.url,
            }),
            createBreadcrumbJsonLd(breadcrumbs),
          ]}
        />
        <header className="relative -mx-6 mb-14 overflow-hidden border-b border-border px-6 pt-14 pb-10 md:-mx-12 md:px-12 md:pt-20">
          {/* The landing's pixel smoke, rising from the header's bottom rule. */}
          <HeroShader className="pointer-events-none absolute inset-x-0 bottom-0 h-full w-full opacity-60 [mask-image:linear-gradient(to_top,black,rgb(0_0_0/0.35)_35%,transparent_70%)]" />
          <div className="relative mx-auto flex max-w-3xl flex-col gap-4">
            <p className="flex items-center gap-2.5 font-mono text-[11px] tracking-[0.18em] text-muted-foreground uppercase">
              <span>{framework}</span>
              <span aria-hidden className="size-1.5 rotate-45 bg-brand" />
              <span>{page.data.category ?? "Docs"}</span>
            </p>
            <h1 className="font-heading text-[2.75rem] leading-[1.05] font-semibold tracking-[-0.035em] text-foreground md:text-[3.5rem]">
              {page.data.title}
            </h1>
            {page.data.description ? (
              <p className="max-w-2xl text-[16px] leading-7 text-muted-foreground">
                {page.data.description}
              </p>
            ) : null}
            <div className="mt-2 flex flex-wrap items-center gap-2">
              <CounterpartChip pathname={page.url} />
              <DocsPageActions
                markdown={markdown}
                githubUrl={`${siteConfig.github}/blob/main/content/docs/${page.path}`}
                markdownUrl={rawPath}
                markdownAbsoluteUrl={absoluteUrl(rawPath)}
                v0Url={v0Url}
              />
            </div>
          </div>
        </header>
        <article className="docs-content relative mx-auto max-w-3xl min-w-0">
          <MDX
            components={getMDXComponents({
              PreviewCard: (props: ComponentProps<typeof PreviewCard>) => (
                <PreviewCard {...props} source={liveSource} />
              ),
            })}
          />
        </article>
        <DocsPager prev={prev} next={next} />
      </div>
      <aside className="sticky top-14 hidden h-[calc(100dvh-3.5rem)] w-60 shrink-0 self-start border-l border-border xl:block">
        <div className="docs-scroll flex h-full flex-col gap-3 overflow-y-auto px-5 pt-14 pb-6">
          <p className="font-mono text-[10.5px] tracking-[0.18em] text-muted-foreground/70 uppercase">
            On this page
          </p>
          <PageToc />
          <div className="mt-auto flex flex-col gap-2 pt-8">
            <BreezeUiCard />
            <ShadcnLabsCard />
            <TracwellCard />
          </div>
        </div>
      </aside>
    </div>
  );
}

export async function generateStaticParams() {
  // /docs/gpui has no page of its own; it shows the default GPUI button.
  return [...source.generateParams(), { slug: [GPUI_SEGMENT] }];
}

export async function generateMetadata({
  params,
}: DocsPageProps): Promise<Metadata> {
  const resolved = await params;
  const page = getDocsPage(resolved.slug);

  if (!page) {
    return {};
  }

  return createDocsPageMetadata({
    title:
      frameworkOf(page.url) === "GPUI"
        ? `${page.data.title} for GPUI`
        : page.data.title,
    description: page.data.description,
    path: page.url,
  });
}

/**
 * Resolves the registry item name a doc page is backed by, read from the
 * `@namespace/<name>` reference in its MDX source (the `<Cmd>` install
 * snippet). The doc slug can differ from the registry name (e.g.
 * `sticky-button` -> `sticky`), so the declared reference is the source of
 * truth. Returns null for pages without a registry item.
 */
function getRegistryItemName(mdxPath: string): string | null {
  try {
    const contents = readFileSync(
      join(process.cwd(), "content", "docs", mdxPath),
      "utf8",
    );
    const match = contents.match(
      new RegExp(`${siteConfig.registryNamespace}/([a-z0-9-]+)`, "i"),
    );
    return match?.[1] ?? null;
  } catch {
    return null;
  }
}

/**
 * The component import from the page's Usage snippet, e.g.
 * `import { HoldButton } from "@/components/evil-buttons/hold-button";`.
 */
function getUsageImport(mdxPath: string): string | null {
  try {
    const contents = readFileSync(
      join(process.cwd(), "content", "docs", mdxPath),
      "utf8",
    );
    const match = contents.match(
      /^import .+ from "@\/components\/evil-buttons\/[^"]+";$/m,
    );
    return match?.[0] ?? null;
  } catch {
    return null;
  }
}

function getDocsPage(slug?: string[]) {
  if (slug?.length === 1 && slug[0] === GPUI_SEGMENT) {
    return source.getPage([GPUI_SEGMENT, DEFAULT_DOCS_SLUG]) ?? null;
  }

  if (slug && slug.length > 0) {
    return source.getPage(slug);
  }

  return (
    source.getPage([DEFAULT_DOCS_SLUG]) ??
    source.getPages().sort((a, b) => a.url.localeCompare(b.url))[0] ??
    null
  );
}
