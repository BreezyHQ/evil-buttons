import { defineConfig, globalIgnores } from "eslint/config";
import jsxA11y from "eslint-plugin-jsx-a11y";
import reactHooks from "eslint-plugin-react-hooks";
import tseslint from "typescript-eslint";

export default defineConfig([
  tseslint.configs.recommended,
  reactHooks.configs.flat["recommended-latest"],
  {
    plugins: { "jsx-a11y": jsxA11y },
    rules: {
      "jsx-a11y/alt-text": ["warn", { elements: ["img"] }],
      "jsx-a11y/aria-props": "warn",
      "jsx-a11y/aria-proptypes": "warn",
      "jsx-a11y/aria-unsupported-elements": "warn",
      "jsx-a11y/role-has-required-aria-props": "warn",
      "jsx-a11y/role-supports-aria-props": "warn",
    },
  },
  globalIgnores([
    // Build output.
    ".output/**",
    ".nitro/**",
    ".vercel/**",
    ".tanstack/**",
    "app/routeTree.gen.ts",
    // wasm-bindgen glue for the GPUI gallery (pnpm demo:build).
    "gpui/target/**",
    // Bklit UI chart source, vendored from the @bklit registry and refreshed
    // with `shadcn add --overwrite`, so local lint fixes wouldn't survive.
    "components/charts/**",
    "components/shimmering-text.tsx",
    // The Rust/GPUI port (and its cargo target dir).
    "gpui/**",
  ]),
]);
