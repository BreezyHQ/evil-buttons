import { isValidElement, type ReactNode } from "react";
import { DocsFrame } from "@/components/docs-frame";
import { GpuiLivePreview } from "@/components/gpui-live-preview";
import { GpuiPreview } from "@/components/gpui-preview";
import { LivePreview, type LiveSource } from "@/components/live-preview";

type PreviewCardProps = {
  /** Kept for existing MDX usage; no longer rendered. */
  title?: string;
  /** Kept for existing MDX usage; no longer rendered. */
  note?: string;
  /**
   * Swap the children for the page's dial-backed preview with live prop
   * controls below it. React pages need `source`, which the docs page
   * injects; GPUI pages look their dials up by demo slug.
   */
  live?: boolean;
  source?: LiveSource;
  children: ReactNode;
};

export function PreviewCard({ live, source, children }: PreviewCardProps) {
  // GPUI demos fill the preview area edge to edge (the iframe centres the
  // button itself), and the hero one gets the live Props panel.
  if (
    isValidElement<{ demo: string; variant?: string }>(children) &&
    children.type === GpuiPreview
  ) {
    const { demo, variant } = children.props;
    if (live && (variant ?? "default") === "default") {
      return <GpuiLivePreview key={demo} slug={demo} />;
    }
    return (
      <DocsFrame innerClassName="relative min-h-104">
        <GpuiPreview
          demo={demo}
          variant={variant}
          className="absolute inset-0 h-auto"
        />
      </DocsFrame>
    );
  }

  if (live && source) {
    return <LivePreview source={source} fallback={children} />;
  }

  return (
    <DocsFrame innerClassName="button-stage flex min-h-104 items-center justify-center px-6 py-10">
      {children}
    </DocsFrame>
  );
}
