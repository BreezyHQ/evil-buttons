"use client";

import { CaretDownIcon } from "@phosphor-icons/react";
import { useRef, useState, type ReactNode } from "react";

/**
 * An even grid of cards with the overflow kept behind a Show more button.
 * Cards arrive already rendered; the ones marked with `data-extra` stay hidden
 * until the button is pressed, so the grid never has to re-render them.
 */
export function TestimonialsGrid({
  children,
  extra,
  className,
}: {
  children: ReactNode;
  extra: number;
  className?: string;
}) {
  const [open, setOpen] = useState(false);
  const grid = useRef<HTMLDivElement>(null);

  const reveal = () => {
    setOpen(true);
    // The button goes away, so keyboard focus moves to the first new card.
    requestAnimationFrame(() => {
      grid.current?.querySelector<HTMLElement>("[data-extra] a")?.focus();
    });
  };

  return (
    <>
      <div
        ref={grid}
        id="more-testimonials"
        data-open={open || undefined}
        className={`group/more ${className ?? ""}`}
      >
        {children}
      </div>
      {extra > 0 && !open ? (
        <div className="mt-6 flex justify-center">
          <button
            type="button"
            onClick={reveal}
            aria-controls="more-testimonials"
            aria-expanded={false}
            className="inline-flex h-10 items-center gap-2 px-4 text-sm font-medium text-muted-foreground transition-colors hover:bg-foreground/5 hover:text-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring"
          >
            Show {extra} more
            <CaretDownIcon className="size-3.5" weight="bold" />
          </button>
        </div>
      ) : null}
    </>
  );
}
