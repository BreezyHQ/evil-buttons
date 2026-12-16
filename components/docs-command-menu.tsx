"use client";

import { FileIcon, MagnifyingGlassIcon } from "@phosphor-icons/react";
import { usePathname, useRouter } from "next/navigation";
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

type DocsNavPage = {
  title: string;
  url: string;
  framework: Framework;
};

const EDITABLE_TAGS = new Set(["INPUT", "TEXTAREA", "SELECT"]);

function isEditableTarget(target: EventTarget | null): boolean {
  const element = target as HTMLElement | null;
  if (!element) return false;
  if (EDITABLE_TAGS.has(element.tagName)) return true;
  return element.isContentEditable;
}

export function DocsCommandMenu({ pages }: { pages: DocsNavPage[] }) {
  const router = useRouter();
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

    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, []);

  return (
    <>
    <button
      type="button"
      onClick={() => setOpen(true)}
      aria-label="Search buttons"
      className="group chamfer-frame flex h-8 items-center gap-2 px-2.5 text-[13px] text-muted-foreground transition-colors [--cut:6px] [--frame:color-mix(in_oklch,var(--foreground)_12%,transparent)] hover:text-foreground hover:[--frame:color-mix(in_oklch,var(--brand)_55%,transparent)] focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring sm:w-56"
    >
      <MagnifyingGlassIcon size={14} weight="bold" />
      <span className="hidden sm:inline">Search buttons…</span>
      <kbd className="ml-auto hidden font-mono text-[10px] tracking-wider text-muted-foreground/70 sm:inline">
        ⌘K
      </kbd>
    </button>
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
                  router.push(page.url);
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
