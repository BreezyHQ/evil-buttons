"use client";

import {
  type ComponentType,
  createElement,
  Suspense,
  use,
  useState,
  useSyncExternalStore,
} from "react";

// One module per button, named after its registry entry and loaded on demand.
// The dial ones pull in dialkit; the static ones only their button.
const modules: Record<string, () => Promise<ComponentType>> = {
  ...import.meta.glob<ComponentType>("./dial/*.tsx", { import: "default" }),
  ...import.meta.glob<ComponentType>("./static/*.tsx", { import: "default" }),
};

const loaded = new Set<string>();
const loading: Record<string, Promise<unknown>> = {};
/** What `use` reads. Never rejects: a chunk that won't load leaves a gap, not an error page. */
const previews: Record<string, Promise<ComponentType>> = {};

function pathOf(registryName: string, dial: boolean) {
  return `./${dial ? "dial" : "static"}/${registryName}.tsx`;
}

function load(path: string) {
  return (loading[path] ??= modules[path]().then(
    (Preview) => {
      loaded.add(path);
      // React sets these fields on promises it has waited for. With them set
      // up front, `use` returns at once instead of suspending for a tick.
      previews[path] = Object.assign(Promise.resolve(Preview), {
        status: "fulfilled",
        value: Preview,
      });
    },
    (error) => {
      delete loading[path]; // the next preload tries again
      throw error;
    },
  ));
}

function Missing() {
  return null;
}

function getPreview(path: string) {
  return (previews[path] ??= load(path).then(
    () => previews[path],
    () => Missing,
  ));
}

export function hasDialPreview(registryName: string) {
  return pathOf(registryName, true) in modules;
}

/** Whether `ButtonPreview` can render this one without waiting. */
export function isPreviewLoaded(registryName: string, dial = false) {
  return loaded.has(pathOf(registryName, dial));
}

/** Loads a preview's module, so `ButtonPreview` renders it at once. Rejects if the chunk can't be loaded. */
export async function preloadPreview(registryName: string, dial = false): Promise<void> {
  const path = pathOf(registryName, dial);
  if (path in modules) await load(path);
}

function LoadedPreview({ path }: { path: string }) {
  return createElement(use(getPreview(path)));
}

const noop = () => () => {};

export function ButtonPreview({
  registryName,
  dial = false,
}: {
  registryName: string;
  dial?: boolean;
}) {
  // True on the server and while hydrating its HTML, then fixed for this mount.
  const [inServerHtml] = useState(
    useSyncExternalStore(noop, () => false, () => true),
  );
  const path = pathOf(registryName, dial);
  if (!(path in modules)) return null;

  // No boundary of its own in server HTML: React streams the contents of large
  // ones after the page and moves them in with a script. One that isn't loaded
  // holds up hydration instead, with the server's HTML still showing.
  if (inServerHtml) return <LoadedPreview path={path} />;

  return (
    <Suspense fallback={null}>
      <LoadedPreview path={path} />
    </Suspense>
  );
}
