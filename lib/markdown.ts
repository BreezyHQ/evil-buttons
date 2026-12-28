import { readFile } from "node:fs/promises";
import path from "node:path";
import type { DocPage } from "@/lib/docs";

function stripFrontmatter(raw: string): string {
  const match = raw.match(/^---\r?\n[\s\S]*?\r?\n---\r?\n?/);
  return match ? raw.slice(match[0].length) : raw;
}

/**
 * A docs page as clean Markdown: an H1 title, the description, then the `.mdx`
 * source without its frontmatter. Served at /raw/<page> for "Copy Markdown",
 * "View as Markdown" and external AI tools. Reads content/docs, so it only
 * works at build time and in dev; the build writes every /raw file.
 */
export async function getPageMarkdown({ slug, title, description }: DocPage): Promise<string> {
  const raw = await readFile(path.join("content/docs", `${slug}.mdx`), "utf8");
  const header = description ? `# ${title}\n\n${description}\n` : `# ${title}\n`;
  return `${header}\n${stripFrontmatter(raw).trim()}\n`;
}
