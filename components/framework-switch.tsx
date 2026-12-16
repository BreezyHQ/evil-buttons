"use client";

import Link from "next/link";
import { usePathname } from "next/navigation";
import { FRAMEWORKS, frameworkOf } from "@/lib/framework";
import { cn } from "@/lib/utils";

const segment =
  "chamfer flex h-7 items-center justify-center px-3 text-[12px] font-medium transition-colors [--cut:4px] focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring";

/** React | GPUI switch at the top of the docs sidebar; the other side keeps the current button. */
export function FrameworkSwitch({
  counterparts,
  className,
}: {
  counterparts: Record<string, string>;
  className?: string;
}) {
  const pathname = usePathname().replace(/\/$/, "") || "/";
  const current = frameworkOf(pathname);

  return (
    <div
      role="group"
      aria-label="Framework"
      className={cn(
        "chamfer-frame grid shrink-0 grid-cols-2 gap-0.5 p-0.5 [--cut:6px] [--frame:color-mix(in_oklch,var(--foreground)_12%,transparent)]",
        className,
      )}
    >
      {FRAMEWORKS.map((framework) =>
        framework === current ? (
          <span
            key={framework}
            aria-current="page"
            className={cn(segment, "bg-brand text-background")}
          >
            {framework}
          </span>
        ) : (
          <Link
            key={framework}
            href={counterparts[pathname] ?? "/docs"}
            className={cn(
              segment,
              "text-muted-foreground hover:bg-foreground/5 hover:text-foreground",
            )}
          >
            {framework}
          </Link>
        ),
      )}
    </div>
  );
}
