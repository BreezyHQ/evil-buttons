import { CargoBlock, CliBlock } from "@/components/cli-block";
import { GpuiPreview } from "@/components/gpui-preview";
import { ClickPowerUp } from "@/components/evil-buttons/click-powerup";
import MinimalButton from "@/components/evil-buttons/minimal";
import StickyButton from "@/components/evil-buttons/sticky";
import ThrusterButton from "@/components/evil-buttons/thruster-button";
import { PreviewCard } from "@/components/preview-card";
import type { MDXComponents } from "mdx/types";
import { isValidElement, type ReactNode } from "react";
import registry from "@/registry.components.json";
import MoviePassButton from "./evil-buttons/movie-pass";
import ShinyButton from "./evil-buttons/shiny-button";
import DitherButton from "./evil-buttons/dither-button";
import ChromeButton from "./evil-buttons/chrome-button";
import { AquaButton } from "./evil-buttons/aqua-button";
import { ThreeDButton } from "./evil-buttons/3d-button";
import { FrameButton } from "./evil-buttons/frame-button";
import { HighlightButton } from "./evil-buttons/highlight-button";
import { CommandButton } from "./evil-buttons/command-button";
import { CopyButton } from "./evil-buttons/copy-button";
import { RevealButton } from "./evil-buttons/reveal-button";
import { HoldButton } from "./evil-buttons/hold-button";
import { SlideToDetonate } from "./detonation/slide-to-detonate";
import { BrutalButton } from "./evil-buttons/brutal-button";
import { ConfettiButton } from "./evil-buttons/confetti-button";
import { DemonicButton } from "./evil-buttons/demonic-button";
import { DoubtButton } from "./evil-buttons/doubt-button";
import EvilEyeButton from "./evil-buttons/evil-eye-button";
import { GlitchButton } from "./evil-buttons/glitch-button";
import { MinecraftButton } from "./evil-buttons/minecraft-button";
import { RealisticSwitch } from "./evil-buttons/realistic-switch";
import TrollButton from "./evil-buttons/troll-button";
import { MorphStatusButton } from "./evil-buttons/morph-status-button";
import { CooldownButton } from "./evil-buttons/cooldown-button";
import { AshBurstButton } from "./evil-buttons/ash-burst-button";
import { TamperSealButton } from "./evil-buttons/tamper-seal-button";
import {
  MorphStatusButtonDemo,
  MorphStatusButtonFailDemo,
} from "./evil-buttons-demos";

type CmdProps = {
  children: ReactNode;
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

function Cmd({ children }: CmdProps) {
  const commands = extractText(children)
    .split("\n")
    .map((line) => line.trim())
    .filter(Boolean);

  // Only components built on UI SDK get the note; SlideToDetonate isn't.
  const usesUiSdk = commands.some((command) =>
    registry.some(
      (item) =>
        command.includes(`@evilbuttons/${item.name}`) &&
        item.dependencies.includes("@ui-sdk/react"),
    ),
  );

  return (
    <>
      <CliBlock commands={commands} />
      {usesUiSdk ? (
      <p className="mt-3 text-[13px] leading-6 text-muted-foreground">
        Built on UI SDK&apos;s Button primitive, so this also installs{" "}
        <InlineCode>@ui-sdk/react</InlineCode> and{" "}
        <InlineCode>@ui-sdk/core</InlineCode>. If your app uses UI SDK, keep{" "}
        <InlineCode>@import &quot;@ui-sdk/core/layer.css&quot;;</InlineCode>{" "}
        above <InlineCode>@import &quot;tailwindcss&quot;;</InlineCode> in your
        global CSS.
      </p>
      ) : null}
    </>
  );
}

function InlineCode({ children }: { children: ReactNode }) {
  return (
    <code className="rounded-md border border-border bg-muted/60 px-1.5 py-px font-mono text-[0.85em] text-foreground">
      {children}
    </code>
  );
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

export function getCustomMDXComponents(): MDXComponents {
  return {
    PreviewCard,
    Cmd,
    GpuiPreview,
    Cargo: CargoBlock,
    ClickPowerUp,
    StickyButton,
    ThrusterButton,
    ShinyButton,
    MoviePassButton,
    MinimalButton,
    EvilButton: ClickPowerUp,
    DitherButton,
    EvilEyeButton,
    Link,
    TrollButton,
    ChromeButton,
    BrutalButton,
    AquaButton,
    ThreeDButton,
    FrameButton,
    HighlightButton,
    GlitchButton,
    CommandButton,
    CopyButton,
    RevealButton,
    DemonicButton,
    HoldButton,
    DoubtButton,
    SlideToDetonate,
    MorphStatusButton,
    MorphStatusButtonDemo,
    MorphStatusButtonFailDemo,
    CooldownButton,
    RealisticSwitch,
    ConfettiButton,
    AshBurstButton,
    MinecraftButton,
    TamperSealButton,
  };
}
