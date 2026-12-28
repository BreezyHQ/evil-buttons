import {
  ArrowUpRightIcon,
  ButterflyIcon,
  GithubLogoIcon,
  LinkedinLogoIcon,
  RedditLogoIcon,
  XLogoIcon,
  YoutubeLogoIcon,
} from "@phosphor-icons/react/dist/ssr";
import type { ComponentType, SVGProps } from "react";
import { TestimonialsGrid } from "@/components/landing/testimonials-grid";
import { testimonials, type Testimonial } from "@/components/landing/testimonials";

/** Two full rows of three show up front; the rest wait behind Show more. */
const VISIBLE = 6;

const platformIcon: Partial<
  Record<Testimonial["platform"], ComponentType<SVGProps<SVGSVGElement>>>
> = {
  x: XLogoIcon,
  github: GithubLogoIcon,
  reddit: RedditLogoIcon,
  bluesky: ButterflyIcon,
  linkedin: LinkedinLogoIcon,
  youtube: YoutubeLogoIcon,
};

function Avatar({ item }: { item: Testimonial }) {
  if (item.avatar) {
    return (
      <img
        src={item.avatar}
        alt=""
        width={36}
        height={36}
        loading="lazy"
        decoding="async"
        className="chamfer size-9 shrink-0 bg-muted object-cover [--cut:6px]"
      />
    );
  }
  return (
    <span
      aria-hidden
      className="chamfer flex size-9 shrink-0 items-center justify-center bg-muted text-sm font-medium text-muted-foreground [--cut:6px]"
    >
      {item.name.slice(0, 1).toUpperCase()}
    </span>
  );
}

/** A one-liner pinned beside a long post reads as a pull quote. */
const isPullQuote = (item: Testimonial, pinned?: boolean) => pinned && item.text.length < 80;

/**
 * A pull quote breaks at its natural pause, after an ellipsis or dash, instead
 * of wherever the width runs out. Only the line break moves; the words stay
 * exactly as posted.
 */
function pullQuoteLines(text: string) {
  return text.replace(/(…|\.\.\.|—)\s+/, "$1\n");
}

function Card({
  item,
  pinned,
  extra,
}: {
  item: Testimonial;
  pinned?: boolean;
  extra?: boolean;
}) {
  const PlatformIcon = platformIcon[item.platform];
  const pull = isPullQuote(item, pinned);
  return (
    <figure
      data-extra={extra || undefined}
      className={extra ? "hidden h-full group-data-open/more:block" : "h-full"}
    >
      <a
        href={item.url}
        target="_blank"
        rel="noopener noreferrer"
        className={`group chamfer-frame flex h-full flex-col transition-colors ${pinned ? "p-6 sm:p-7" : "p-5"} [--cut:12px] [--fill:var(--background)] hover:[--frame:color-mix(in_oklch,var(--foreground)_30%,transparent)] focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring`}
      >
        <figcaption className="flex items-center gap-3">
          <Avatar item={item} />
          <span className="min-w-0 flex-1">
            <span className="block truncate text-sm font-medium">{item.name}</span>
            {item.handle ? (
              <span className="block truncate font-mono text-xs text-muted-foreground">
                {item.handle}
              </span>
            ) : null}
          </span>
          {PlatformIcon ? (
            <PlatformIcon aria-hidden className="size-4 shrink-0 text-muted-foreground" />
          ) : null}
        </figcaption>
        <blockquote
          className={`mt-4 whitespace-pre-line text-foreground/90 ${
            pull
              ? "flex flex-1 items-center text-2xl leading-snug font-medium tracking-[-0.02em] sm:text-[1.7rem]"
              : pinned
                ? "flex-1 text-lg leading-relaxed sm:text-xl"
                : "flex-1 text-[15px] leading-relaxed"
          }`}
        >
          {pull ? <span>{pullQuoteLines(item.text)}</span> : item.text}
        </blockquote>
        <span className="mt-4 inline-flex items-center gap-1 text-xs text-muted-foreground transition-colors group-hover:text-foreground">
          View post
          <ArrowUpRightIcon className="size-3" />
        </span>
      </a>
    </figure>
  );
}

/**
 * Quotes from real posts: the pinned ones larger in a row on top, the rest in a
 * an even three-column grid of equal-height cards. Hidden when empty.
 */
export function TestimonialsSection() {
  if (testimonials.length === 0) return null;
  const pinned = testimonials.filter((item) => item.pinned);
  const rest = testimonials.filter((item) => !item.pinned);
  return (
    <section className="bg-background px-4 pt-24 sm:px-6 sm:pt-32">
      <div className="mx-auto max-w-5xl">
        <h2 className="mx-auto max-w-md text-center text-3xl font-semibold tracking-[-0.03em] text-balance sm:text-4xl">
          What people are saying
        </h2>
        {pinned.length > 0 ? (
          <div className="mt-12 grid gap-3 sm:grid-cols-2">
            {pinned.map((item) => (
              <Card key={item.url} item={item} pinned />
            ))}
          </div>
        ) : null}
        <TestimonialsGrid
          extra={Math.max(0, rest.length - VISIBLE)}
          className={`grid gap-3 sm:grid-cols-2 lg:grid-cols-3 ${pinned.length > 0 ? "mt-3" : "mt-12"}`}
        >
          {rest.map((item, index) => (
            <Card key={item.url} item={item} extra={index >= VISIBLE} />
          ))}
        </TestimonialsGrid>
      </div>
    </section>
  );
}
