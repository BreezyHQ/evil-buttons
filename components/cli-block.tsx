"use client";

import { BunIcon, NpmIcon, PnpmIcon, YarnIcon } from "@/assets/icons";
import { useConfig, type PackageManager, type Primitive } from "@/hooks/use-config";
import CopyButton from "@/components/copy-button";
import { DocsFrame } from "@/components/docs-frame";
import { cn } from "@/lib/utils";
import { useState, type ReactNode } from "react";

export const packageCommands: Record<PackageManager, string> = {
  npm: "npx shadcn@latest add",
  yarn: "yarn shadcn@latest add",
  bun: "bunx --bun shadcn@latest add",
  pnpm: "pnpm dlx shadcn@latest add",
};

const managers: PackageManager[] = ["pnpm", "npm", "yarn", "bun"];

const managerMeta: Record<
  PackageManager,
  { icon: typeof NpmIcon; activeClassName: string }
> = {
  npm: { icon: NpmIcon, activeClassName: "text-[#C3292F]" },
  yarn: { icon: YarnIcon, activeClassName: "text-[#3592BD]" },
  bun: { icon: BunIcon, activeClassName: "text-foreground" },
  pnpm: { icon: PnpmIcon, activeClassName: "text-[#F69220]" },
};

export function PackageManagerTabs({
  value,
  onChange,
  className,
}: {
  value: PackageManager;
  onChange: (manager: PackageManager) => void;
  className?: string;
}) {
  return (
    <div
      role="tablist"
      aria-label="Package manager"
      className={cn(
        "docs-scroll flex min-w-0 items-center overflow-x-auto",
        className,
      )}
    >
      {managers.map((manager) => {
        const { icon: Icon, activeClassName } = managerMeta[manager];
        const active = manager === value;

        return (
          <button
            key={manager}
            type="button"
            role="tab"
            aria-selected={active}
            onClick={() => onChange(manager)}
            className={cn(
              "flex h-7 shrink-0 items-center gap-1.5 rounded-md px-1.5 text-xs transition-colors focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring",
              active
                ? activeClassName
                : "text-muted-foreground hover:text-foreground",
            )}
          >
            <Icon className="size-3.5" />
            <span>{manager}</span>
          </button>
        );
      })}
    </div>
  );
}

const primitives: { value: Primitive; label: string }[] = [
  { value: "ui-sdk", label: "UI SDK" },
  { value: "plain", label: "Plain" },
];

/** `@evilbuttons/hold-button` → `@evilbuttons/hold-button-plain`. */
function toPlain(command: string) {
  return command.replace(/(@evilbuttons\/[a-z0-9-]+)/gi, "$1-plain");
}

function Code({ children }: { children: ReactNode }) {
  return (
    <code className="rounded-md border border-border bg-muted/60 px-1.5 py-px font-mono text-[0.85em] text-foreground">
      {children}
    </code>
  );
}

/**
 * The shadcn install command. Buttons built on UI SDK (`uiSdk`) also offer a
 * plain build, a native element with no UI SDK dependency.
 */
export function CliBlock({
  commands,
  uiSdk = false,
}: {
  commands: string[];
  uiSdk?: boolean;
}) {
  const { packageManager, primitive, setConfig } = useConfig();
  const plain = uiSdk && primitive === "plain";
  const items = plain ? commands.map(toPlain) : commands;
  const value = `${packageCommands[packageManager]} ${items.join(" ")}`.trim();

  return (
    <>
      <DocsFrame
        header={
          <>
            <PackageManagerTabs
              value={packageManager}
              onChange={(manager) => setConfig({ packageManager: manager })}
              className="-ml-1.5"
            />
            <div className="flex shrink-0 items-center gap-1">
              {uiSdk ? (
                <div
                  role="radiogroup"
                  aria-label="Build"
                  className="flex items-center rounded-md border border-border p-0.5"
                >
                  {primitives.map(({ value: option, label }) => (
                    <button
                      key={option}
                      type="button"
                      role="radio"
                      aria-checked={primitive === option}
                      onClick={() => setConfig({ primitive: option })}
                      className={cn(
                        "h-6 rounded-[5px] px-2 text-[11px] font-medium transition-colors focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring",
                        primitive === option
                          ? "bg-foreground/10 text-foreground"
                          : "text-muted-foreground hover:text-foreground",
                      )}
                    >
                      {label}
                    </button>
                  ))}
                </div>
              ) : null}
              <CopyButton
                className="shrink-0"
                code={value}
                outcome={{
                  name: "install_command_copied",
                  properties: {
                    source: "docs_cli",
                    package_manager: packageManager,
                    registry_items: items,
                  },
                }}
              />
            </div>
          </>
        }
      >
        <pre className="docs-scroll overflow-x-auto px-4 py-3.5 text-[13px] leading-6">
          <code className="font-mono text-foreground/85">{value}</code>
        </pre>
      </DocsFrame>
      {uiSdk ? (
        <p className="mt-3 text-[13px] leading-6 text-muted-foreground">
          {plain ? (
            <>
              The plain build renders a native <Code>button</Code> with the same
              props and visuals, and no UI SDK dependency.
            </>
          ) : (
            <>
              Built on UI SDK&apos;s Button primitive, so this also installs{" "}
              <Code>@ui-sdk/react</Code> and <Code>@ui-sdk/core</Code>. If your
              app uses UI SDK, keep{" "}
              <Code>@import &quot;@ui-sdk/core/layer.css&quot;;</Code> above{" "}
              <Code>@import &quot;tailwindcss&quot;;</Code> in your global CSS.
              Rather skip it? Switch to Plain.
            </>
          )}
        </p>
      ) : null}
    </>
  );
}

export const CARGO_CRATE = "evilbuttons";
export const CARGO_ADD = `cargo add ${CARGO_CRATE}`;
/** The crate's source: gpui/ in the public Evil Buttons repo. */
export const CARGO_GIT = "https://github.com/radiumcoders/Evil-Buttons";

const cargoTabs = {
  cargo: { label: "cargo", value: CARGO_ADD },
  toml: { label: "Cargo.toml", value: `[dependencies]\n${CARGO_CRATE} = "0.1"` },
  git: { label: "git", value: `${CARGO_ADD} --git ${CARGO_GIT}` },
} as const;

/** GPUI install snippet: `cargo add`, the Cargo.toml line, or straight from git. Same frame as CliBlock. */
export function CargoBlock() {
  const [tab, setTab] = useState<keyof typeof cargoTabs>("cargo");
  const value = cargoTabs[tab].value;

  return (
    <DocsFrame
      header={
        <>
          <div role="tablist" aria-label="Install with" className="-ml-1.5 flex min-w-0 items-center">
            {(Object.keys(cargoTabs) as (keyof typeof cargoTabs)[]).map((key) => (
              <button
                key={key}
                type="button"
                role="tab"
                aria-selected={tab === key}
                onClick={() => setTab(key)}
                className={cn(
                  "flex h-7 shrink-0 items-center gap-1.5 rounded-md px-1.5 text-xs transition-colors focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring",
                  tab === key ? "text-[#DEA584]" : "text-muted-foreground hover:text-foreground",
                )}
              >
                <RustIcon className="size-3.5" />
                <span>{cargoTabs[key].label}</span>
              </button>
            ))}
          </div>
          <CopyButton
            className="shrink-0"
            code={value}
            outcome={{
              name: "install_command_copied",
              properties: { source: "docs_cli", package_manager: `gpui-${tab}`, registry_items: [CARGO_CRATE] },
            }}
          />
        </>
      }
    >
      <pre className="docs-scroll overflow-x-auto px-4 py-3.5 text-[13px] leading-6">
        <code className="font-mono text-foreground/85">{value}</code>
      </pre>
    </DocsFrame>
  );
}

/** Rust's gear mark, simplified. */
function RustIcon({ className }: { className?: string }) {
  return (
    <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round" className={className} aria-hidden>
      <circle cx="12" cy="12" r="7.5" />
      <path d="M12 2v2.5M12 19.5V22M2 12h2.5M19.5 12H22M4.9 4.9l1.8 1.8M17.3 17.3l1.8 1.8M4.9 19.1l1.8-1.8M17.3 6.7l1.8-1.8" />
      <path d="M9 15V9h3.5a1.75 1.75 0 0 1 0 3.5H9m3.5 0L15 15" />
    </svg>
  );
}
