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
    ];
  },
};

const withMDX = createMDX();

export default withMDX(nextConfig);
