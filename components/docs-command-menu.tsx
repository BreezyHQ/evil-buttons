"use client";

import { FileIcon, MagnifyingGlassIcon } from "@phosphor-icons/react";
import { useNavigate } from "@tanstack/react-router";
import { usePathname } from "@/lib/navigation";
import { useEffect, useState } from "react";
import {
  Command,
  CommandDialog,
  CommandEmpty,
  CommandGroup,
  CommandInput,
  CommandItem,
  CommandList,
} from "@/components/ui/command";
import { frameworkOf, type Framework } from "@/lib/framework";
import { cn } from "@/lib/utils";

type DocsNavPage = {
  title: string;
  url: string;
  framework: Framework;
};

/** Fired by every search button; one menu owns the dialog and ⌘K. */
const OPEN_EVENT = "docs:search";

export function DocsSearchButton({ className }: { className?: string }) {
  return (
    <button
      type="button"
      onClick={() => window.dispatchEvent(new Event(OPEN_EVENT))}
      className={cn(
        "chamfer-frame flex h-8 w-full items-center gap-2 px-2.5 text-[13px] text-muted-foreground transition-colors [--cut:6px] [--frame:color-mix(in_oklch,var(--foreground)_12%,transparent)] hover:text-foreground hover:[--frame:color-mix(in_oklch,var(--brand)_55%,transparent)] focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring",
        className,
      )}
    >
      <MagnifyingGlassIcon size={14} weight="bold" />
      Search buttons…
      <kbd className="ml-auto font-mono text-[10px] tracking-wider text-muted-foreground/70">⌘K</kbd>
    </button>
  );
}

const EDITABLE_TAGS = new Set(["INPUT", "TEXTAREA", "SELECT"]);

function isEditableTarget(target: EventTarget | null): boolean {
  const element = target as HTMLElement | null;
  if (!element) return false;
  if (EDITABLE_TAGS.has(element.tagName)) return true;
  return element.isContentEditable;
}

export function DocsCommandMenu({ pages }: { pages: DocsNavPage[] }) {
  const navigate = useNavigate();
  const [open, setOpen] = useState(false);
  // Search the buttons of the framework you're reading.
  const framework = frameworkOf(usePathname());

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.defaultPrevented) return;
      if (event.isComposing) return;
      if (!(event.metaKey || event.ctrlKey)) return;
      if (event.key.toLowerCase() !== "k") return;
      if (isEditableTarget(event.target)) return;

      event.preventDefault();
      setOpen((value) => !value);
    };

    const onOpen = () => setOpen(true);
    window.addEventListener("keydown", onKeyDown);
    window.addEventListener(OPEN_EVENT, onOpen);
    return () => {
      window.removeEventListener("keydown", onKeyDown);
      window.removeEventListener(OPEN_EVENT, onOpen);
    };
  }, []);

  return (
    <>
    <CommandDialog
      open={open}
      onOpenChange={setOpen}
      title="Search docs"
      description="Jump to a button documentation page"
      className="font-display"
    >
      <Command>
        <CommandInput placeholder="Search buttons…" />
        <CommandList>
          <CommandEmpty>No pages found.</CommandEmpty>
          <CommandGroup heading="Buttons">
            {pages
              .filter((page) => page.framework === framework)
              .map((page) => (
              <CommandItem
                key={page.url}
                value={`${page.title} ${page.url}`}
                onSelect={() => {
                  setOpen(false);
                  void navigate({ to: page.url });
                }}
              >
                <FileIcon />
                <span>{page.title}</span>
              </CommandItem>
            ))}
          </CommandGroup>
        </CommandList>
      </Command>
    </CommandDialog>
    </>
  );
}
