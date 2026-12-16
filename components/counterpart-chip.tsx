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
      className="group chamfer-frame inline-flex h-8 items-center gap-1.5 font-medium px-3 text-[13px] text-foreground/80 transition-colors [--cut:6px] [--fill:color-mix(in_oklch,var(--background)_85%,transparent)] [--frame:color-mix(in_oklch,var(--foreground)_14%,transparent)] hover:text-foreground hover:[--frame:color-mix(in_oklch,var(--brand)_60%,transparent)] focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring"
    >
      Get this button for {other}
      <ArrowRightIcon
        aria-hidden
        size={12}
        weight="bold"
        className="text-brand transition-transform group-hover:translate-x-0.5"
      />
    </Link>
  );
}
