"use client";

import Link from "next/link";
import { usePathname } from "next/navigation";
import { FRAMEWORKS, frameworkOf } from "@/lib/framework";
import { cn } from "@/lib/utils";

const segment =
  "flex h-7 items-center justify-center rounded-md text-[12px] font-medium transition-colors focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-sidebar-ring";

/** React | GPUI switch at the top of the docs sidebar; the other side keeps the current button. */
export function FrameworkSwitch({
  counterparts,
}: {
  counterparts: Record<string, string>;
}) {
  const pathname = usePathname().replace(/\/$/, "") || "/";
  const current = frameworkOf(pathname);

  return (
    <div
      role="group"
      aria-label="Framework"
      className="mx-4 mb-2 grid shrink-0 grid-cols-2 gap-0.5 rounded-lg border border-border p-0.5"
    >
      {FRAMEWORKS.map((framework) =>
        framework === current ? (
          <span
            key={framework}
            aria-current="page"
            className={cn(
              segment,
              "bg-sidebar-accent text-sidebar-accent-foreground shadow-xs",
            )}
          >
            {framework}
          </span>
        ) : (
          <Link
            key={framework}
            href={counterparts[pathname] ?? "/docs"}
            className={cn(
              segment,
              "text-sidebar-foreground/55 hover:text-sidebar-accent-foreground",
            )}
          >
            {framework}
          </Link>
        ),
      )}
    </div>
  );
}
