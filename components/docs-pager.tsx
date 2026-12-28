import { ArrowLeftIcon, ArrowRightIcon } from "@phosphor-icons/react/dist/ssr";
import Link from "@/components/link";
import { cn } from "@/lib/utils";

type PagerPage = { title: string; url: string } | null;

const card =
  "group chamfer-frame flex flex-col gap-1 px-5 py-4 transition-colors [--cut:12px] [--frame:color-mix(in_oklch,var(--foreground)_10%,transparent)] hover:[--frame:color-mix(in_oklch,var(--brand)_60%,transparent)] focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring";

/** Previous / next button, in sidebar order, at the foot of each page. */
export function DocsPager({ prev, next }: { prev: PagerPage; next: PagerPage }) {
  if (!prev && !next) return null;

  return (
    <nav aria-label="More buttons" className="mx-auto mt-20 grid max-w-3xl gap-3 sm:grid-cols-2">
      {prev ? (
        <Link href={prev.url} className={card}>
          <span className="flex items-center gap-1.5 font-mono text-[10.5px] tracking-[0.18em] text-muted-foreground uppercase">
            <ArrowLeftIcon size={11} weight="bold" className="transition-transform group-hover:-translate-x-0.5" />
            Previous
          </span>
          <span className="font-heading text-lg font-semibold tracking-tight text-foreground group-hover:text-brand">
            {prev.title}
          </span>
        </Link>
      ) : (
        <span aria-hidden className="hidden sm:block" />
      )}
      {next ? (
        <Link href={next.url} className={cn(card, "items-end text-right")}>
          <span className="flex items-center gap-1.5 font-mono text-[10.5px] tracking-[0.18em] text-muted-foreground uppercase">
            Next
            <ArrowRightIcon size={11} weight="bold" className="transition-transform group-hover:translate-x-0.5" />
          </span>
          <span className="font-heading text-lg font-semibold tracking-tight text-foreground group-hover:text-brand">
            {next.title}
          </span>
        </Link>
      ) : null}
    </nav>
  );
}
