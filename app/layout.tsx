import {
  Chakra_Petch,
  Geist,
  Geist_Mono,
  JetBrains_Mono,
  Pixelify_Sans,
} from "next/font/google";
import type { Metadata } from "next";
import "./globals.css";
import { JsonLd } from "@/components/seo/json-ld";
import { ThemeProvider } from "@/components/theme-provider";
import { THEME_STORAGE_KEY } from "@/lib/theme-preference";
import { cn } from "@/lib/utils";
import {
  createOrganizationJsonLd,
  createSoftwareApplicationJsonLd,
  createWebSiteJsonLd,
  rootMetadata,
} from "@/lib/seo";
import { Analytics } from "@vercel/analytics/next";
import { SpeedInsights } from "@vercel/speed-insights/next";
import { TracwellAnalytics } from "@/components/tracwell-analytics";
import { PageDetonation } from "@/components/detonation/page-detonation";

const geistSans = Geist({
  variable: "--font-geist-sans",
  subsets: ["latin"],
});

const geistMono = Geist_Mono({
  variable: "--font-geist-mono",
  subsets: ["latin"],
});

// Boxy display face for the site chrome: landing, navbar and docs. Live
// button previews stay on Geist (see .button-stage in globals.css).
const chakraPetch = Chakra_Petch({
  variable: "--font-chakra-petch",
  subsets: ["latin"],
  weight: ["400", "500", "600", "700"],
});

// Site monospace: labels, code blocks and install commands.
const jetbrainsMono = JetBrains_Mono({
  variable: "--font-jetbrains-mono",
  subsets: ["latin"],
});

const pixelVar = Pixelify_Sans({
  variable: "--font-pixel",
  subsets: ["latin"],
});

// Keep rootMetadata as the SEO source of truth; restate title/description here
// so the root layout exports complete document metadata without relying only on
// the imported object.
export const metadata: Metadata = {
  ...rootMetadata,
  title: {
    default: "Evil Buttons — Animated button components for shadcn/ui",
    template: "%s | Evil Buttons",
  },
  description:
    "Interactive, animated button components for shadcn/ui, built with React, Tailwind CSS and Motion. Live previews, documented props and one-command installs. Open source.",
};

// Runs before paint so the persisted/system theme is applied without a flash of
// the wrong color scheme. Kept dependency-free and rendered as the first node in
// <body> so it executes during HTML parse, before the app content is painted.
const themeInitScript = `(function(){try{var t=localStorage.getItem(${JSON.stringify(
  THEME_STORAGE_KEY,
)});if(t!=="light"&&t!=="dark"){t=window.matchMedia("(prefers-color-scheme: dark)").matches?"dark":"light";}document.documentElement.classList.toggle("dark",t==="dark");}catch(e){}})();`;

export default function RootLayout({
  children,
}: Readonly<{
  children: React.ReactNode;
}>) {
  return (
    <html
      lang="en"
      suppressHydrationWarning
      className={cn(
        geistSans.variable,
        geistMono.variable,
        chakraPetch.variable,
        jetbrainsMono.variable,
        "h-full font-sans antialiased",
        pixelVar.variable,
      )}
    >
      <body className="flex h-full flex-col overflow-hidden">
        <script dangerouslySetInnerHTML={{ __html: themeInitScript }} />
        <JsonLd
          data={[
            createWebSiteJsonLd(),
            createOrganizationJsonLd(),
            createSoftwareApplicationJsonLd(),
          ]}
        />
        <Analytics />
        <SpeedInsights />
        <TracwellAnalytics />
        {/*
          Toast provider intentionally omitted. Copy/async feedback is already
          inline on controls (e.g. CopyButton aria-label + icon swap). Mount
          Sonner only when a real cross-app async feedback need appears — do not
          add an unused toaster solely for audit score.
        */}
        <ThemeProvider>{children}</ThemeProvider>
        <PageDetonation />
      </body>
    </html>
  );
}
