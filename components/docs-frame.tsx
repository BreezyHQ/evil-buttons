import type { ReactNode } from "react";
import { cn } from "@/lib/utils";

type DocsFrameProps = {
  /** Slim row rendered inside the outer shell, above the inner card. */
  header?: ReactNode;
  children: ReactNode;
  className?: string;
  innerClassName?: string;
};

/**
 * Double-bezel container shared by docs blocks: a tinted chamfered shell with
 * an optional header row, wrapping a framed inner card that holds the content.
 * Same cut corners as the landing page.
 */
export function DocsFrame({
  header,
  children,
  className,
  innerClassName,
}: DocsFrameProps) {
  return (
    <div
      className={cn(
        "chamfer mt-5 bg-muted/60 p-1 [--cut:14px] dark:bg-muted/30",
        className,
      )}
    >
      {header ? (
        <div className="flex h-9 items-center justify-between gap-3 pr-1 pl-2.5">
          {header}
        </div>
      ) : null}
      <div
        className={cn(
          "chamfer-frame overflow-hidden [--cut:10px]",
          innerClassName,
        )}
      >
        {children}
      </div>
    </div>
  );
}
