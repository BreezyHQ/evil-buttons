import { type ComponentProps, useMemo } from "react";
import { BreezeUiCard } from "@/components/breeze-ui";
import { CounterpartChip } from "@/components/counterpart-chip";
import { DocsPageActions } from "@/components/docs-page-actions";
import { DocsPager } from "@/components/docs-pager";
import { HeroShader } from "@/components/landing/hero-shader";
import type { LiveSource } from "@/components/live-preview";
import { getMDXComponents } from "@/components/mdx";
import { PageToc } from "@/components/page-toc";
import { PreviewCard } from "@/components/preview-card";
import { JsonLd } from "@/components/seo/json-ld";
import { ShadcnLabsCard } from "@/components/shadcn-labs";
import { TracwellCard } from "@/components/tracwell-card";
import { gpuiPrompt, reactPrompt } from "@/lib/agent-prompt";
import { findDocPage, getLoadedDoc } from "@/lib/docs";
import { getPager } from "@/lib/docs-nav";
import {
  absoluteUrl,
  createBreadcrumbJsonLd,
  createTechArticleJsonLd,
  getDocsBreadcrumbs,
  siteConfig,
} from "@/lib/seo";

/** One docs page. The route's loader has already loaded its chunk. */
export function DocsPage({ slug }: { slug?: string }) {
  const page = findDocPage(slug)!;
  const { default: Body, registryName, usageImport, rustApi } = getLoadedDoc(page.slug);

  const components = useMemo(() => {
    const prompt = { importLine: usageImport ?? "", docsUrl: absoluteUrl(page.url) };
    const installCommand = `npx shadcn@latest add ${absoluteUrl(`/r/${registryName}.json`)}`;
    const source: LiveSource | undefined =
      registryName && usageImport
        ? {
            registryName,
            getPrompt: (props) =>
              rustApi
                ? gpuiPrompt({ ...prompt, rustApi }, props)
                : reactPrompt({ ...prompt, installCommand }, props),
          }
        : undefined;
    return getMDXComponents({
      PreviewCard: (props: ComponentProps<typeof PreviewCard>) => (
        <PreviewCard {...props} source={source} />
      ),
    });
  }, [page.url, registryName, usageImport, rustApi]);

  const breadcrumbs = getDocsBreadcrumbs(page.url, page.title);
  const rawPath = `/raw/${page.slug}`;
  // v0 only takes the React button.
  const v0Url = registryName && !rustApi
    ? `https://v0.dev/chat/api/open?url=${encodeURIComponent(
        absoluteUrl(`/r/${registryName}.json`),
      )}`
    : undefined;
  const { prev, next } = getPager(page.url);

  return (
    <div className="flex w-full">
      <div className="min-w-0 flex-1 px-6 pb-24 md:px-12">
        <JsonLd
          data={[
            createTechArticleJsonLd({
              title: page.title,
              description: page.description,
              path: page.url,
            }),
            createBreadcrumbJsonLd(breadcrumbs),
          ]}
        />
        <header className="relative -mx-6 mb-10 overflow-hidden border-b border-border px-6 pt-16 pb-8 md:-mx-12 md:px-12 md:pt-14">
          {/* The landing's pixel smoke, flipped to hang down from the top edge. */}
          <HeroShader className="pointer-events-none absolute inset-x-0 top-0 h-full w-full -scale-y-100 opacity-70 [mask-image:linear-gradient(to_top,black,rgb(0_0_0/0.4)_35%,transparent_75%)]" />
          <div className="relative mx-auto flex max-w-3xl flex-col gap-3">
            <div className="flex flex-wrap items-center justify-between gap-x-6 gap-y-3">
              <h1 className="font-heading text-[2.5rem] leading-[1.1] font-semibold tracking-[-0.035em] text-foreground">
                {page.title}
              </h1>
              <div className="flex flex-wrap items-center gap-2">
                <CounterpartChip pathname={page.url} />
                <DocsPageActions
                  githubUrl={`${siteConfig.github}/blob/main/content/docs/${page.slug}.mdx`}
                  markdownUrl={rawPath}
                  markdownAbsoluteUrl={absoluteUrl(rawPath)}
                  v0Url={v0Url}
                />
              </div>
            </div>
            {page.description ? (
              <p className="max-w-2xl text-[15px] leading-7 text-muted-foreground">
                {page.description}
              </p>
            ) : null}
          </div>
        </header>
        <article className="docs-content relative mx-auto max-w-3xl min-w-0">
          {rustApi ? (
            <p className="text-[13px] text-muted-foreground">
              Previews on this page show the React version of the button.
            </p>
          ) : null}
          <Body components={components} />
        </article>
        <DocsPager prev={prev} next={next} />
      </div>
      <aside className="sticky top-0 hidden h-dvh w-60 shrink-0 self-start border-l border-border xl:block">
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
