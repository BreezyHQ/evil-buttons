import { preloadPreview } from "@/components/landing/previews";
import { showcase } from "@/components/landing/showcase";

export function wrapShowcase(index: number) {
  return ((index % showcase.length) + showcase.length) % showcase.length;
}

/** The cards on stage around `active`: two before, the main one, two after. */
export function showcaseAround(active: number) {
  return [-2, -1, 0, 1, 2].map((offset) => ({
    offset,
    item: showcase[wrapShowcase(active + offset)],
  }));
}

/** Registry names of the cards in the carousel's first paint. */
export const INITIAL_SHOWCASE = showcaseAround(0).map(({ item }) => item.registryName);

/**
 * For the home route's loader. Apart from the carousel, so the loader doesn't
 * pull it in. A card that fails to load stays empty; the page still opens.
 */
export async function preloadShowcase() {
  await Promise.allSettled(INITIAL_SHOWCASE.map((name) => preloadPreview(name)));
}
