import { CARGO_ADD } from "@/components/cli-block";
import { toJsx } from "@/components/landing/previews/live-props";

/** The builder of a GPUI button, read from its Props table by lib/mdx-plugins.ts. */
export type RustApi = { newArgs: string[]; methods: string[] };

type PromptPage = {
  /** The component import from the page's Usage snippet. */
  importLine: string;
  docsUrl: string;
};

export function reactPrompt(
  { importLine, docsUrl, installCommand }: PromptPage & { installCommand: string },
  props: Record<string, unknown>,
) {
  const name = importLine.match(/^import\s+(?:\{\s*)?(\w+)/)?.[1] ?? "Button";

  return `Add the Evil Buttons ${name} component to this project, configured exactly as below.

1. Install it with the shadcn CLI:

${installCommand}

2. Import it where it is needed:

${importLine}

3. Render it with these props:

${toJsx(name, props)}

Keep every prop value as listed. Wire any event callbacks (onClick, onConfirm, and so on) to the real action at the call site. Docs: ${docsUrl}
`;
}

/**
 * The preview's controls are the React button's, so each setting says where it
 * goes on the Rust builder. A few have no method of the same name.
 */
export function gpuiPrompt(
  { importLine, docsUrl, rustApi }: PromptPage & { rustApi: RustApi },
  props: Record<string, unknown>,
) {
  const name = importLine.match(/::(\w+)/)?.[1] ?? "Button";
  const { children, ...rest } = props;
  const settings = children === undefined ? rest : { label: children, ...rest };
  const lines = Object.entries(settings)
    .filter(([, value]) => value !== undefined && typeof value !== "function")
    .map(([key, value]) => {
      const method = key.replace(/[A-Z]/g, (c) => `_${c.toLowerCase()}`);
      const target = rustApi.methods.includes(method)
        ? `.${method}(…)`
        : rustApi.newArgs.includes(method)
          ? `argument of ${name}::new`
          : "no method with this name: use the closest one in the docs, or skip it";
      return `- ${key} (${target}): ${JSON.stringify(value)}`;
    });

  return `Add the Evil Buttons ${name} GPUI component to this Rust project, configured as below.

1. Add the crate:

${CARGO_ADD}

2. Import it where it is needed:

${importLine}

3. Build it with these settings. The names are the React component's, with the matching part of the Rust builder in brackets. Numbers that are times are milliseconds, so pass Duration::from_millis:

${lines.join("\n")}

Wire any callbacks (on_click, on_confirm, and so on) to the real action at the call site. Docs: ${docsUrl}
`;
}
