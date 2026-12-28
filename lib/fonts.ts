import chakraPetch400 from "@/app/fonts/chakra-petch-latin-400.woff2?url";
import chakraPetch500 from "@/app/fonts/chakra-petch-latin-500.woff2?url";
import chakraPetch600 from "@/app/fonts/chakra-petch-latin-600.woff2?url";

/**
 * Fonts to preload on every page: the Chakra Petch weights that set the navbar,
 * headings and docs text on the first screen. The other faces in app/fonts.css
 * download when text first uses them.
 */
export const preloadFonts: string[] = [chakraPetch400, chakraPetch500, chakraPetch600];
