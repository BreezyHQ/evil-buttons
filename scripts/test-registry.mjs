import { readFile, readdir } from "node:fs/promises";
import { resolve, dirname } from "node:path";
import { fileURLToPath } from "node:url";
import { toPlainSource } from "./plain-source.mjs";
import { PLAIN_SUFFIX } from "./plain-item.mjs";

const __dirname = dirname(fileURLToPath(import.meta.url));
const root = resolve(__dirname, "..");
const registryDir = resolve(root, "public/r");
const docsDir = resolve(root, "content/docs");

function normalizeNewlines(value) {
  return value.replace(/\r\n/g, "\n").trimEnd();
}

function fail(message) {
  errors.push(message);
}

const errors = [];

const indexRaw = await readFile(resolve(registryDir, "index.json"), "utf8");
const index = JSON.parse(indexRaw);

if (index.name !== "evil-buttons") {
  fail("index.json: expected name to be evil-buttons");
}

const manifest = JSON.parse(
  await readFile(resolve(root, "registry.components.json"), "utf8"),
);
// The landing carousel lists every component in its showcase.
const showcaseSource = await readFile(
  resolve(root, "components/landing/showcase.ts"),
  "utf8",
);

const indexNames = index.items.map((item) => item.name);
const manifestNames = manifest.map((item) => item.name);

for (const name of manifestNames) {
  if (!indexNames.includes(name)) {
    fail(`Manifest item not in index.json: ${name}`);
  }
}

for (const name of indexNames) {
  if (!manifestNames.includes(name)) {
    fail(`index.json item not in registry.components.json: ${name}`);
  }
}

for (const entry of manifest) {
  // Docs pages import buttons by exportName; see lib/mdx-plugins.ts.
  // Word-boundary match so "GridButton" doesn't satisfy a "Button" check.
  const exported = new RegExp(
    `^export (?:default )?(?:(?:function|const) |\\{[^}]*)?\\b${entry.exportName}\\b`,
    "m",
  );

  if (!exported.test(await readFile(resolve(root, entry.file), "utf8"))) {
    fail(`${entry.file} does not export ${entry.exportName} (${entry.name})`);
  }

  if (!showcaseSource.includes(`registryName: "${entry.name}"`)) {
    fail(
      `components/landing/showcase.ts does not list ${entry.name}`,
    );
  }
}
const jsonFiles = (await readdir(registryDir))
  .filter((file) => file.endsWith(".json") && file !== "index.json")
  .map((file) => file.replace(/\.json$/, ""));

for (const name of indexNames) {
  if (!jsonFiles.includes(name)) {
    fail(`Missing registry item file: public/r/${name}.json`);
  }
}

for (const name of jsonFiles) {
  // `<name>-plain` builds sit beside their item and stay out of the index.
  const base = name.endsWith(PLAIN_SUFFIX) ? name.slice(0, -PLAIN_SUFFIX.length) : name;
  if (!indexNames.includes(base)) {
    fail(`Orphan registry file not listed in index.json: public/r/${name}.json`);
  }
}

const docFiles = await readdir(docsDir);
const docContents = await Promise.all(
  docFiles
    .filter((file) => file.endsWith(".mdx"))
    .map(async (file) => ({
      file,
      content: await readFile(resolve(docsDir, file), "utf8"),
    })),
);

for (const name of indexNames) {
  const itemPath = resolve(registryDir, `${name}.json`);
  let item;

  try {
    item = JSON.parse(await readFile(itemPath, "utf8"));
  } catch {
    fail(`Could not parse public/r/${name}.json`);
    continue;
  }

  if (item.name !== name) {
    fail(`public/r/${name}.json: name field is "${item.name}"`);
  }

  if (item.type !== "registry:ui") {
    fail(`public/r/${name}.json: expected type registry:ui`);
  }

  if (!Array.isArray(item.files) || item.files.length === 0) {
    fail(`public/r/${name}.json: files array is missing or empty`);
    continue;
  }

  const indexItem = index.items.find((entry) => entry.name === name);
  const indexPaths = indexItem?.files ?? [];

  for (const fileEntry of item.files) {
    const sourcePath = resolve(root, fileEntry.path);

    try {
      const source = normalizeNewlines(await readFile(sourcePath, "utf8"));
      const embedded = normalizeNewlines(fileEntry.content ?? "");

      if (!embedded) {
        fail(`public/r/${name}.json: missing embedded content for ${fileEntry.path}`);
      } else if (embedded !== source) {
        fail(
          `public/r/${name}.json is stale for ${fileEntry.path}. Run pnpm registry:build`,
        );
      }
    } catch {
      fail(`Source file missing for ${name}: ${fileEntry.path}`);
    }

    if (!indexPaths.includes(fileEntry.path)) {
      fail(
        `index.json files list missing ${fileEntry.path} for registry item "${name}"`,
      );
    }
  }

  const hasDoc = docContents.some(({ content }) =>
    content.includes(`@evilbuttons/${name}`),
  );

  if (!hasDoc) {
    fail(`No docs page references @evilbuttons/${name}`);
  }
}

// Buttons on UI SDK ship a `-plain` build too; it must exist, be current,
// and carry no @ui-sdk dependency.
for (const component of manifest) {
  if (!component.dependencies?.includes("@ui-sdk/react")) continue;
  const name = `${component.name}${PLAIN_SUFFIX}`;
  let item;
  try {
    item = JSON.parse(await readFile(resolve(registryDir, `${name}.json`), "utf8"));
  } catch {
    fail(`Missing public/r/${name}.json. Run pnpm registry:build`);
    continue;
  }
  const source = await readFile(resolve(root, component.file), "utf8");
  const expected = normalizeNewlines(toPlainSource(source.replace(/\r\n/g, "\n")));
  if (normalizeNewlines(item.files?.[0]?.content ?? "") !== expected) {
    fail(`public/r/${name}.json is stale. Run pnpm registry:build`);
  }
  if (item.dependencies?.some((dep) => dep.startsWith("@ui-sdk/"))) {
    fail(`public/r/${name}.json still depends on UI SDK`);
  }
  if (/@ui-sdk\//.test(expected)) {
    fail(`public/r/${name}.json still imports UI SDK`);
  }
}

// Every docs page, React and GPUI, reads Preview → Install → Usage before
// any Variants: people come to copy the button first, explore it second.
const DOC_ORDER = ["Preview", "Install", "Usage", "Variants"];
const gpuiDir = resolve(docsDir, "gpui");
const gpuiDocs = await Promise.all(
  (await readdir(gpuiDir))
    .filter((file) => file.endsWith(".mdx"))
    .map(async (file) => ({
      file: `gpui/${file}`,
      content: await readFile(resolve(gpuiDir, file), "utf8"),
    })),
);
for (const { file, content } of [...docContents, ...gpuiDocs]) {
  const headings = [...content.matchAll(/^## (.+?)\s*$/gm)].map((m) => m[1]);
  const order = headings.filter((heading) => DOC_ORDER.includes(heading));
  const expected = DOC_ORDER.filter((heading) => order.includes(heading));
  if (order.join() !== expected.join()) {
    fail(
      `${file}: sections must go ${DOC_ORDER.join(" → ")} (found ${order.join(" → ")})`,
    );
  }
}

if (errors.length > 0) {
  console.error("Registry test failed:\n");
  for (const error of errors) {
    console.error(`- ${error}`);
  }
  process.exit(1);
}

console.log(`Registry test passed (${indexNames.length} items).`);
