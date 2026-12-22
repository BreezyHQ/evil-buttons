import type { ReactNode } from "react";
import { DocsShell } from "@/components/docs-shell";
import { getCounterparts, getDocsPages, getDocsSections } from "@/lib/docs-nav";

export default function DocsLayout({ children }: { children: ReactNode }) {
  const pages = getDocsPages();

  return (
    <DocsShell
      componentPages={pages}
      sections={{
        React: getDocsSections("React", pages),
        GPUI: getDocsSections("GPUI", pages),
      }}
      counterparts={getCounterparts(pages)}
    >
      {children}
    </DocsShell>
  );
}
