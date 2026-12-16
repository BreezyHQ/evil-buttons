import {
  ArrowUpRightIcon,
  ButterflyIcon,
  GithubLogoIcon,
  LinkedinLogoIcon,
  RedditLogoIcon,
  XLogoIcon,
  YoutubeLogoIcon,
} from "@phosphor-icons/react/dist/ssr";
import Image from "next/image";
import type { ComponentType, SVGProps } from "react";
import { testimonials, type Testimonial } from "@/components/landing/testimonials";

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
      <Image
        src={item.avatar}
        alt=""
        width={36}
        height={36}
        unoptimized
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

function Card({ item }: { item: Testimonial }) {
  const PlatformIcon = platformIcon[item.platform];
  return (
    <figure className="mb-3 break-inside-avoid">
      <a
        href={item.url}
        target="_blank"
        rel="noopener noreferrer"
        className="group chamfer-frame block p-5 transition-colors [--cut:12px] [--fill:var(--background)] hover:[--frame:color-mix(in_oklch,var(--foreground)_30%,transparent)] focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring"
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
        <blockquote className="mt-4 text-[15px] leading-relaxed whitespace-pre-line text-foreground/90">
          {item.text}
        </blockquote>
        <span className="mt-4 inline-flex items-center gap-1 text-xs text-muted-foreground transition-colors group-hover:text-foreground">
          View post
          <ArrowUpRightIcon className="size-3" />
        </span>
      </a>
    </figure>
  );
}

/** Quotes from real posts, in a masonry of chamfered cards. Hidden when empty. */
export function TestimonialsSection() {
  if (testimonials.length === 0) return null;
  return (
    <section className="bg-background px-4 pt-24 sm:px-6 sm:pt-32">
      <div className="mx-auto max-w-5xl">
        <h2 className="mx-auto max-w-md text-center text-3xl font-semibold tracking-[-0.03em] text-balance sm:text-4xl">
          What people are saying
        </h2>
        <div className="mt-12 columns-1 gap-3 sm:columns-2 lg:columns-3">
          {testimonials.map((item) => (
            <Card key={item.url} item={item} />
          ))}
        </div>
      </div>
    </section>
  );
}
