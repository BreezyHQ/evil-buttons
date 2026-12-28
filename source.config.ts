import { defineConfig, defineDocs } from "fumadocs-mdx/config";
import { pageSchema } from "fumadocs-core/source/schema";
import z from "zod";
import { DOCS_CATEGORIES } from "./lib/docs-categories.ts";
import { rehypeCodeBlocks, remarkButtons } from "./lib/mdx-plugins.ts";

export const docs = defineDocs({
  dir: "content/docs",
  docs: {
    schema: pageSchema.extend({
      category: z.enum(DOCS_CATEGORIES).optional(),
      image: z.string().optional(),
      links: z
        .object({
          github: z.string().url().optional(),
          doc: z.string().url().optional(),
          api: z.string().url().optional(),
        })
        .optional(),
    }),
  },
});

export default defineConfig({
  mdxOptions: {
    // Search data and a table of contents would ship in every page's chunk;
    // search only uses titles and PageToc reads the headings from the page.
    remarkStructureOptions: false,
    remarkHeadingOptions: { generateToc: false },
    remarkPlugins: (plugins) => [...plugins, remarkButtons],
    rehypePlugins: (plugins) => [...plugins, rehypeCodeBlocks],
  },
});
