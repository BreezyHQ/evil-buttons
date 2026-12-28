// Checks that every button in registry.components.json has a GPUI (Rust)
// version: the button in the evilbuttons crate, a gallery demo and a docs page.
// Node built-ins only, so CI can run it without installing anything.
//
//   node scripts/check-gpui.mjs [root]
import { readFile, readdir } from "node:fs/promises";
import { resolve, dirname } from "node:path";
import { fileURLToPath } from "node:url";

const __dirname = dirname(fileURLToPath(import.meta.url));
const root = process.argv[2]
  ? resolve(process.argv[2])
  : resolve(__dirname, "..");

const CRATE = "gpui/crates/evilbuttons/src";
const DEMOS = "gpui/crates/gallery/src/demos";
const DOCS = "content/docs/gpui";

async function read(path) {
  const source = await readFile(resolve(root, path), "utf8");
  return source.replace(/\r\n/g, "\n");
}

async function readOptional(path) {
  try {
    return await read(path);
  } catch (error) {
    if (error.code === "ENOENT") return null;
    throw error;
  }
}

/** Removes Rust comments, and blanks string contents unless `keepStrings`. */
function stripRust(source, { keepStrings = false } = {}) {
  let out = "";
  let i = 0;

  while (i < source.length) {
    if (source.startsWith("//", i)) {
      const end = source.indexOf("\n", i);
      i = end === -1 ? source.length : end;
      continue;
    }

    if (source.startsWith("/*", i)) {
      // Rust block comments nest.
      let depth = 1;
      i += 2;
      while (i < source.length && depth > 0) {
        if (source.startsWith("/*", i)) {
          depth += 1;
          i += 2;
        } else if (source.startsWith("*/", i)) {
          depth -= 1;
          i += 2;
        } else {
          i += 1;
        }
      }
      out += " ";
      continue;
    }

    const rest = source.slice(i, i + 16);
    const raw = /\w/.test(source[i - 1] ?? "") ? null : /^b?r(#*)"/.exec(rest);
    if (raw || source[i] === '"') {
      const start = i;
      if (raw) {
        const close = source.indexOf(`"${raw[1]}`, i + raw[0].length);
        i = close === -1 ? source.length : close + 1 + raw[1].length;
      } else {
        i += 1;
        while (i < source.length && source[i] !== '"') {
          i += source[i] === "\\" ? 2 : 1;
        }
        i += 1;
      }
      out += keepStrings ? source.slice(start, i) : '""';
      continue;
    }

    // Char literals such as '"' must not open a string; lifetimes fall through.
    const char = /^'(?:\\[^\n]?[^'\n]*|[^\\'\n]{1,2})'/.exec(rest);
    if (char) {
      out += "' '";
      i += char[0].length;
      continue;
    }

    out += source[i];
    i += 1;
  }

  return out;
}

/** Flattens a `use` tree (`a::{B, c::D as E}`) into `{ path, name, alias }`. */
function expandUse(tree, prefix = []) {
  const text = tree.trim();
  const brace = text.indexOf("{");

  if (brace === -1) {
    if (!text) return [];
    const [target, alias] = text.split(/\s+as\s+/);
    const path = [
      ...prefix,
      ...target.split("::").map((part) => part.trim()).filter(Boolean),
    ];
    const name = path.pop();
    return [{ path, name, alias: alias?.trim() ?? name }];
  }

  const head = [
    ...prefix,
    ...text
      .slice(0, brace)
      .split("::")
      .map((part) => part.trim())
      .filter(Boolean),
  ];
  const parts = [];
  let depth = 0;
  let current = "";
  for (const char of text.slice(brace + 1, text.lastIndexOf("}"))) {
    if (char === "," && depth === 0) {
      parts.push(current);
      current = "";
      continue;
    }
    if (char === "{") depth += 1;
    if (char === "}") depth -= 1;
    current += char;
  }
  parts.push(current);
  return parts.flatMap((part) => expandUse(part, head));
}

function declaredModules(source) {
  return new Set(
    [...source.matchAll(/\bmod\s+(\w+)\s*;/g)].map((match) => match[1]),
  );
}

function mentions(source, name) {
  return new RegExp(`\\b${name}\\b`).test(source);
}

/** Rust modules in a folder: `x.rs`, or everything under `x/`. */
async function readModules(dir, rootFile) {
  const modules = new Map();
  let entries;
  try {
    entries = await readdir(resolve(root, dir), {
      recursive: true,
      withFileTypes: true,
    });
  } catch (error) {
    if (error.code === "ENOENT") return modules;
    throw error;
  }

  for (const entry of entries) {
    if (!entry.isFile() || !entry.name.endsWith(".rs")) continue;
    const path = resolve(entry.parentPath, entry.name)
      .slice(resolve(root, dir).length + 1)
      .replaceAll("\\", "/");
    if (path === rootFile) continue;
    const name = path.split("/")[0].replace(/\.rs$/, "");
    const known = modules.get(name);
    modules.set(name, {
      name,
      file: known?.file ?? `${dir}/${path}`,
      source: `${known?.source ?? ""}\n${await read(`${dir}/${path}`)}`,
    });
  }
  return modules;
}

const manifest = JSON.parse(await read("registry.components.json"));

// The crate: which button each module defines, and what lib.rs exports.
const libSource = stripRust((await readOptional(`${CRATE}/lib.rs`)) ?? "");
const crateModules = await readModules(CRATE, "lib.rs");
const libModules = declaredModules(libSource);
const libExports = [
  ...libSource.matchAll(/\bpub\s+use\s+([^;]+);/g),
].flatMap((match) => expandUse(match[1]));

/** Public button type name -> the module that defines it. */
const crateButtons = new Map();
for (const rustModule of crateModules.values()) {
  const source = stripRust(rustModule.source);
  for (const [, type] of source.matchAll(/\bpub\s+struct\s+(\w+)/g)) {
    // Buttons render; option enums and helper structs don't.
    const renders = new RegExp(
      `\\bimpl\\b[^{;]*\\b(?:RenderOnce|Render|IntoElement|Element)\\s+for\\s+${type}\\b`,
    );
    if (renders.test(source)) crateButtons.set(type, rustModule);
  }
}

function exportedFrom(rustModule, type) {
  return libExports.some(
    ({ path, name }) =>
      path.filter((part) => part !== "crate" && part !== "self")[0] ===
        rustModule.name &&
      (name === "*" || name === type),
  );
}

// The gallery: each demo file by the slug it answers to.
const demosSource = stripRust((await readOptional(`${DEMOS}/mod.rs`)) ?? "");
const demoModules = await readModules(DEMOS, "mod.rs");
const declaredDemos = declaredModules(demosSource);
const allBody =
  /\bALL\s*:[^=]*=\s*&?\s*\[([\s\S]*?)\]\s*;/.exec(demosSource)?.[1] ?? "";
const listedDemos = new Set(
  [...allBody.matchAll(/\b(\w+)::[A-Z]\w*/g)].map((match) => match[1]),
);

const demosBySlug = new Map();
for (const demo of demoModules.values()) {
  const source = stripRust(demo.source, { keepStrings: true });
  const slug = /\bslug\s*:\s*"([^"]+)"/.exec(source)?.[1];
  if (!slug) continue;
  // If two files share a slug, the one the gallery lists is the real one.
  if (!demosBySlug.has(slug) || listedDemos.has(demo.name)) {
    demosBySlug.set(slug, demo);
  }
}

/** Names of the evilbuttons types a demo imports and uses. */
function crateTypesUsed(demo) {
  const source = stripRust(demo.source);
  const imports = [
    ...source.matchAll(/\buse\s+(?:::)?(evilbuttons\s*::[^;]+);/g),
  ].flatMap((match) => expandUse(match[1]));
  const body = source.replace(/\buse\s+[^;]+;/g, "");

  const used = new Set(
    [...body.matchAll(/\bevilbuttons::(\w+)/g)].map((match) => match[1]),
  );
  for (const { name, alias } of imports) {
    if (name === "*") {
      for (const type of crateButtons.keys()) {
        if (mentions(body, type)) used.add(type);
      }
    } else if (mentions(body, alias)) {
      used.add(name);
    }
  }
  return [...used];
}

const problems = [];

for (const entry of manifest) {
  const missing = [];
  const { name, exportName, docSlug } = entry;
  problems.push({ name, missing });

  if (!docSlug) {
    missing.push(`registry.components.json: "${name}" has no docSlug`);
    continue;
  }

  // Suggested file names, following the ones already there.
  const demoName = docSlug.replaceAll("-", "_").replace(/^(?=\d)/, "_");
  const moduleName = demoName.replace(/_button$/, "");
  const demo = demosBySlug.get(docSlug);

  // (a) The button in the crate. Its Rust name can differ from the React one,
  // so take it from the demo; fall back to the React name without a demo.
  const used = demo ? crateTypesUsed(demo) : [];
  const belongsToOther = (type) =>
    manifest.some((other) => other !== entry && other.exportName === type);
  const own = used.filter((type) => !belongsToOther(type));
  const buttons = own.filter((type) => crateButtons.has(type));
  const isReady = (type) => {
    const rustModule = crateButtons.get(type);
    return libModules.has(rustModule.name) && exportedFrom(rustModule, type);
  };
  const type =
    buttons.find(isReady) ??
    buttons[0] ??
    own.find((candidate) => candidate === exportName) ??
    own.find((candidate) => /^[A-Z]/.test(candidate)) ??
    exportName;
  const rustModule = crateButtons.get(type);

  if (!rustModule) {
    missing.push(
      `Rust button: add ${CRATE}/${moduleName}.rs with a public \`${type}\` that implements RenderOnce, then add \`mod ${moduleName};\` and \`pub use ${moduleName}::*;\` to ${CRATE}/lib.rs`,
    );
  } else {
    if (!libModules.has(rustModule.name)) {
      missing.push(
        `Rust button: ${rustModule.file} is not declared. Add \`mod ${rustModule.name};\` to ${CRATE}/lib.rs`,
      );
    }
    if (!exportedFrom(rustModule, type)) {
      missing.push(
        `Rust button: \`${type}\` is not exported. Add \`pub use ${rustModule.name}::*;\` to ${CRATE}/lib.rs`,
      );
    }
  }

  // (b) The gallery demo.
  if (!demo) {
    missing.push(
      `Gallery demo: add ${DEMOS}/${demoName}.rs with \`slug: "${docSlug}"\`, then add \`mod ${demoName};\` and \`${demoName}::DEMO\` (in ALL) to ${DEMOS}/mod.rs`,
    );
  } else {
    if (own.length === 0) {
      missing.push(
        `Gallery demo: ${demo.file} does not use this button. Import it from \`evilbuttons\` and render it${
          used.length > 0 ? ` (it only uses ${used.join(", ")})` : ""
        }`,
      );
    }
    if (!declaredDemos.has(demo.name)) {
      missing.push(
        `Gallery demo: ${demo.file} is not declared. Add \`mod ${demo.name};\` to ${DEMOS}/mod.rs`,
      );
    }
    if (!listedDemos.has(demo.name)) {
      missing.push(
        `Gallery demo: ${demo.file} is not listed. Add \`${demo.name}::DEMO\` to ALL in ${DEMOS}/mod.rs`,
      );
    }
  }

  // (c) The docs page, which previews the React button. Commented-out or
  // code-sample previews don't count.
  const page = `${DOCS}/${docSlug}.mdx`;
  const pageSource = await readOptional(page);
  const preview = `<PreviewCard live><${exportName} /></PreviewCard>`;
  if (pageSource === null) {
    missing.push(`Docs page: add ${page} with \`${preview}\``);
  } else {
    const rendered = pageSource
      .replace(/\{\/\*[\s\S]*?\*\/\}|<!--[\s\S]*?-->/g, "")
      .replace(/^(`{3,})[\s\S]*?^\1/gm, "");
    // Demo wrappers count too, e.g. MorphStatusButtonDemo.
    const button = new RegExp(`<PreviewCard\\b[^>]*>\\s[\\s\\S]*?<${exportName}(?:Demo)?\\b`);
    if (!button.test(rendered)) {
      missing.push(`Docs page: ${page} has no preview. Add \`${preview}\``);
    }
  }
}

const incomplete = problems.filter(({ missing }) => missing.length > 0);

if (incomplete.length > 0) {
  console.error("GPUI check failed. Every button needs a GPUI (Rust) version.\n");
  for (const { name, missing } of incomplete) {
    console.error(`${name}:`);
    for (const message of missing) {
      console.error(`- ${message}`);
    }
    console.error("");
  }
  console.error('See "GPUI version" in CONTRIBUTING.md.');
  process.exit(1);
}

console.log(`GPUI check passed (${manifest.length} buttons).`);
