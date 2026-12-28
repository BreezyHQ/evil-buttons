import { existsSync, readFileSync } from "node:fs";
import type { Element, Root as HastRoot } from "hast";
import { toHtml } from "hast-util-to-html";
import { toString } from "hast-util-to-string";
import type { Root as MdastRoot } from "mdast";
import type { MdxJsxFlowElement, MdxJsxTextElement } from "mdast-util-mdx-jsx";
import { SKIP, visit } from "unist-util-visit";
import type { VFile } from "vfile";
import registry from "../registry.components.json" with { type: "json" };

type ButtonImport = { from: string; named: boolean };

/** Docs-only demos that MDX pages can use next to the registry's buttons. */
const DEMOS = ["MorphStatusButtonDemo", "MorphStatusButtonFailDemo"];

const buttonImports = new Map<string, ButtonImport>([
  ...registry.map(({ exportName, file }): [string, ButtonImport] => {
    const source = readFileSync(file, "utf8");
    const from = `@/${file.replace(/\.tsx$/, "")}`;
    return [exportName, { from, named: !/^export default /m.test(source) }];
  }),
  ...DEMOS.map((name): [string, ButtonImport] => [
    name,
    { from: "@/components/evil-buttons-demos", named: true },
  ]),
]);

const usesUiSdk = new Set(
  registry
    .filter((item) => item.dependencies.includes("@ui-sdk/react"))
    .map((item) => item.name),
);

function importNode(name: string, { from, named }: ButtonImport) {
  const local = { type: "Identifier", name };
  return {
    type: "mdxjsEsm",
    value: "",
    data: {
      estree: {
        type: "Program",
        sourceType: "module",
        body: [
          {
            type: "ImportDeclaration",
            attributes: [],
            source: { type: "Literal", value: from },
            specifiers: [
              named
                ? { type: "ImportSpecifier", imported: local, local }
                : { type: "ImportDefaultSpecifier", local },
            ],
          },
        ],
      },
    },
  };
}

/**
 * Makes each page import exactly the buttons it shows, so opening one button's
 * docs never downloads the other fifty. Also exports what the page header and
 * live preview need from the source:
 * - `registryName`: from the `@evilbuttons/<name>` in the install snippet (the
 *   slug can differ, e.g. `sticky-button` → `sticky`); null without an item.
 * - `usageImport`: the component import in the Usage snippet.
 */
export function remarkButtons() {
  return (tree: MdastRoot, file: VFile) => {
    const used = new Set<string>();
    visit(tree, (node) => {
      if (node.type !== "mdxJsxFlowElement" && node.type !== "mdxJsxTextElement") return;
      const element = node as MdxJsxFlowElement | MdxJsxTextElement;
      if (element.name && buttonImports.has(element.name)) used.add(element.name);
      // Only buttons built on UI SDK get the install block's UI SDK | Plain choice.
      if (element.name === "Cmd") {
        const names = JSON.stringify(element.children).matchAll(/@evilbuttons\/([a-z0-9-]+)/g);
        if ([...names].some(([, name]) => usesUiSdk.has(name))) {
          element.attributes.push({ type: "mdxJsxAttribute", name: "uiSdk", value: null });
        }
      }
    });
    for (const name of used) {
      tree.children.unshift(importNode(name, buttonImports.get(name)!) as never);
    }

    const source = String(file.value);
    const name = source.match(/@evilbuttons\/([a-z0-9-]+)/i)?.[1];
    const exports = (file.data["mdx-export"] ??= []) as { name: string; value: unknown }[];
    exports.push(
      {
        name: "registryName",
        value: name && existsSync(`public/r/${name}.json`) ? name : null,
      },
      {
        name: "usageImport",
        value:
          source.match(/^import .+ from "@\/components\/evil-buttons\/[^"]+";$/m)?.[0] ?? null,
      },
    );
  };
}

/**
 * Turns each highlighted `<pre>` into `<CodeBlock code html />`. As a string it
 * costs React one node instead of an element per token.
 */
export function rehypeCodeBlocks() {
  return (tree: HastRoot) => {
    visit(tree, "element", (node: Element, index, parent) => {
      if (node.tagName !== "pre" || !parent || index === undefined) return;
      const { class: className, className: classNames, ...properties } = node.properties;
      delete properties.icon;
      node.properties = {
        class: ["docs-scroll overflow-x-auto bg-transparent p-0 text-sm", className, classNames]
          .flat()
          .filter(Boolean)
          .join(" "),
        ...properties,
      };
      visit(node, { type: "element", tagName: "code" }, (code: Element) => {
        code.properties.class = "font-mono text-sm";
      });
      const attribute = (name: string, value: string) => ({
        type: "mdxJsxAttribute",
        name,
        value,
      });
      parent.children[index] = {
        type: "mdxJsxFlowElement",
        name: "CodeBlock",
        attributes: [
          attribute("code", toString(node).trimEnd()),
          attribute("html", toHtml(node)),
        ],
        children: [],
      } as never;
      return SKIP;
    });
  };
}
