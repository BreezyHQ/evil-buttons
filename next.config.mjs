import { createMDX } from "fumadocs-mdx/next";

/** @type {import("next").NextConfig} */
const nextConfig = {
  async redirects() {
    return [
      // PillButton was replaced by RealisticSwitch before launch.
      {
        source: "/docs/pill-button",
        destination: "/docs/realistic-switch",
        permanent: true,
      },
      // The "part of Shadcn Labs" announcement page; they're a sponsor now.
      {
        source: "/shadcn-labs",
        destination: "/",
        permanent: true,
      },
      // gpui.evilbuttons.com was its own site; its docs now live under /docs/gpui.
      // Only takes effect once that domain points at this project.
      ...[
        ["/", "/docs/gpui"],
        ["/docs", "/docs/gpui"],
        ["/docs/:slug", "/docs/gpui/:slug"],
        ["/:path*", "/:path*"],
      ].map(([source, path]) => ({
        source,
        has: [{ type: "host", value: "gpui.evilbuttons.com" }],
        destination: `https://www.evilbuttons.com${path}`,
        permanent: true,
      })),
    ];
  },
};

const withMDX = createMDX();

export default withMDX(nextConfig);
