"use client";

import Link from "next/link";
import { usePathname } from "next/navigation";
import { FRAMEWORKS, frameworkOf } from "@/lib/framework";
import { cn } from "@/lib/utils";

/**
 * React | GPUI at the top of the docs sidebar: two text tabs on a hairline,
 * with a blue underline that slides to the current one. The other tab keeps
 * the current button.
 */
export function FrameworkSwitch({
  counterparts,
  className,
}: {
  counterparts: Record<string, string>;
  className?: string;
}) {
  const pathname = usePathname().replace(/\/$/, "") || "/";
  const current = frameworkOf(pathname);
  const index = FRAMEWORKS.indexOf(current);

  return (
    <div
      role="group"
      aria-label="Framework"
      className={cn("relative grid shrink-0 grid-cols-2 border-b border-border", className)}
    >
      {FRAMEWORKS.map((framework) => {
        const active = framework === current;
        const label = (
          <span className="flex items-center justify-center gap-1.5">
            {framework}
            <span className="font-mono text-[10px] tracking-wider text-muted-foreground/60">
              {framework === "React" ? "TSX" : "RUST"}
            </span>
          </span>
        );
        const tab =
          "flex h-9 items-center justify-center text-[13px] font-medium transition-colors focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring";

        return active ? (
          <span key={framework} aria-current="page" className={cn(tab, "text-foreground")}>
            {label}
          </span>
        ) : (
          <Link
            key={framework}
            href={counterparts[pathname] ?? "/docs"}
            className={cn(tab, "text-muted-foreground hover:text-foreground")}
          >
            {label}
          </Link>
        );
      })}
      <span
        aria-hidden
        className="absolute -bottom-px left-0 h-0.5 w-1/2 bg-brand transition-transform duration-300 ease-[cubic-bezier(0.22,1,0.36,1)] motion-reduce:transition-none"
        style={{ transform: `translateX(${index * 100}%)` }}
      />
    </div>
  );
}
