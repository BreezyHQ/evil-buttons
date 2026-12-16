import { ArrowRightIcon } from "@phosphor-icons/react/dist/ssr";
import Link from "next/link";
import { counterpartUrl, DOCS_ROOT, frameworkOf } from "@/lib/framework";
import { source } from "@/lib/source";

/**
 * "Get this button for <other framework>", beside a docs page's Copy Markdown
 * and Open actions. Hidden when the button hasn't been ported yet.
 */
export function CounterpartChip({ pathname }: { pathname: string }) {
  const other = frameworkOf(pathname) === "React" ? "GPUI" : "React";
  const urls = new Set(source.getPages().map((page) => page.url));
  const href = counterpartUrl(pathname, (url) => urls.has(url));
  if (Object.values(DOCS_ROOT).includes(href)) return null;

  return (
    <Link
      href={href}
      className="group inline-flex h-8 items-center gap-1.5 rounded-md bg-background/70 px-3 text-[13px] font-medium text-foreground/80 backdrop-blur-md transition-colors hover:bg-background/90 hover:text-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring"
    >
      Get this button for {other}
      <ArrowRightIcon
        aria-hidden
        size={12}
        weight="bold"
        className="text-muted-foreground transition-colors group-hover:text-foreground"
      />
    </Link>
  );
}
