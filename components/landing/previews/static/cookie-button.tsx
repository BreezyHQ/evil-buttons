"use client";

import { CookieButton } from "@/components/evil-buttons/cookie-button";

export default function StaticCookieButtonPreview() {
  return <CookieButton resetAfter={3000} />;
}
