/**
 * Real, public posts about Evil Buttons, quoted verbatim. Every entry links to
 * its source; nothing here is written or edited by us. The section stays
 * hidden while the list is empty.
 */
export type Testimonial = {
  platform: "x" | "github" | "reddit" | "hn" | "bluesky" | "linkedin" | "youtube" | "producthunt" | "blog" | "other";
  name: string;
  handle: string | null;
  avatar: string | null;
  /** Verbatim. Line breaks are kept. */
  text: string;
  url: string;
};

export const testimonials: Testimonial[] = [];
