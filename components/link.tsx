import { Link as RouterLink } from "@tanstack/react-router";
import type { ComponentPropsWithRef } from "react";

export type LinkProps = Omit<ComponentPropsWithRef<"a">, "href"> & { href: string };

/**
 * An `<a>` for the site's own pages, navigated on the client. Takes a plain
 * `href` string, since most urls here come from data; pages load on hover, not
 * when a link scrolls into view (the sidebar alone has 50 of them).
 */
export default function Link({ href, ...props }: LinkProps) {
  const [to, hash] = href.split("#");
  return (
    <RouterLink
      to={to}
      hash={hash}
      // The docs mark the current page themselves.
      activeProps={{}}
      activeOptions={{ exact: true }}
      {...props}
    />
  );
}
