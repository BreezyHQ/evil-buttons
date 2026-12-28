// Turns wasm-bindgen's output into the bundle the docs iframes load:
//
//   <out>/index.html                       always revalidated
//   <out>/assets/gallery.<hash>.js         content-hashed, so these can be
//   <out>/assets/gallery_bg.<hash>.wasm    cached forever
//
// build-demo.sh runs this after wasm-bindgen. It only needs Node, so it can also
// re-bundle an existing gallery.js + gallery_bg.wasm without a Rust toolchain:
//
//   node gpui/scripts/hash-demo.mjs <dir with gallery.js + gallery_bg.wasm> [out]
import { createHash } from "node:crypto";
import { mkdir, readFile, readdir, rm, writeFile } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const gpui = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const [source, out = join(gpui, "../public/demo")] = process.argv.slice(2);
if (!source) {
  console.error("usage: node gpui/scripts/hash-demo.mjs <wasm-bindgen output dir> [out dir]");
  process.exit(1);
}

const assets = join(out, "assets");
await mkdir(assets, { recursive: true });

/** Copies a file to assets/<name>.<hash>.<ext> and returns its new name. */
async function emit(name, ext) {
  const contents = await readFile(join(source, `${name}.${ext}`));
  const hash = createHash("sha256").update(contents).digest("hex").slice(0, 16);
  const file = `${name}.${hash}.${ext}`;
  await writeFile(join(assets, file), contents);
  console.log(`assets/${file}  ${(contents.length / 1e6).toFixed(2)} MB`);
  return file;
}

const js = await emit("gallery", "js");
const wasm = await emit("gallery_bg", "wasm");

let html = await readFile(join(gpui, "crates/gallery/index.html"), "utf8");
for (const [placeholder, file] of [["__GALLERY_JS__", js], ["__GALLERY_WASM__", wasm]]) {
  if (!html.includes(placeholder)) throw new Error(`index.html has no ${placeholder}`);
  html = html.replaceAll(placeholder, `./assets/${file}`);
}
await writeFile(join(out, "index.html"), html);

// Drop earlier builds' bundles, now that nothing points at them.
for (const file of await readdir(assets)) {
  const hashed = /^gallery(_bg)?\.[0-9a-f]{16}\.(js|wasm)$/.test(file);
  if (hashed && file !== js && file !== wasm) await rm(join(assets, file));
}
