import { isValidElement, type ReactNode } from "react";
import type { MDXComponents } from "mdx/types";
import { CargoBlock, CliBlock } from "@/components/cli-block";
import { GpuiPreview } from "@/components/gpui-preview";
import { PreviewCard } from "@/components/preview-card";

type CmdProps = {
  children: ReactNode;
  /** Set at build time by lib/mdx-plugins.ts. */
  uiSdk?: boolean;
};

type LinkProps = {
  children: ReactNode;
  href: string;
  _blank?: boolean;
};

function extractText(node: ReactNode): string {
  if (typeof node === "string" || typeof node === "number") {
    return String(node);
  }

  if (Array.isArray(node)) {
    return node.map((child) => extractText(child)).join("");
  }

  if (isValidElement<{ children?: ReactNode }>(node)) {
    return extractText(node.props.children);
  }

  return "";
}

function Cmd({ children, uiSdk }: CmdProps) {
  const commands = extractText(children)
    .split("\n")
    .map((line) => line.trim())
    .filter(Boolean);

  return <CliBlock commands={commands} uiSdk={uiSdk} />;
}

function Link({ children, href, _blank }: LinkProps) {
  if (_blank) {
    return (
      <a
        href={href}
        target="_blank"
        rel="noopener noreferrer"
        className="font-medium text-foreground underline decoration-border underline-offset-4 transition-colors hover:text-primary"
      >
        {children}
      </a>
    );
  }
  return (
    <a
      href={href}
      className="font-medium text-foreground underline decoration-border underline-offset-4 transition-colors hover:text-primary"
    >
      {children}
    </a>
  );
}

/**
 * Components every docs page can use. The buttons aren't listed: each page
 * imports the ones it shows (remarkButtons in lib/mdx-plugins.ts).
 */
export function getCustomMDXComponents(): MDXComponents {
  return { PreviewCard, Cmd, GpuiPreview, Cargo: CargoBlock, Link };
}
