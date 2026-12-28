import type { ComponentType } from "react";
import type { UrlObject } from "url";
import Link, { type LinkProps } from "@/components/link";

/**
 * FrameButton ships to Next.js projects, so its source imports `next/link` and
 * the `Route` type. This site isn't on Next: vite.config.ts and tsconfig.json
 * point both imports here, and the registry source stays as users install it.
 * It's typed to take Next's url objects too, but the docs only pass strings.
 */
export default Link as ComponentType<Omit<LinkProps, "href"> & { href: string | UrlObject }>;
export type Route = string;
