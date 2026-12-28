// no-inline keeps each avatar a lazy-loaded file instead of a data URL in the JS.
import alperortac from "@/assets/img/testimonials/alperortac.webp?no-inline";
import draexon from "@/assets/img/testimonials/draexon_.webp?no-inline";
import evilrabbit from "@/assets/img/testimonials/evilrabbit_.webp?no-inline";
import initBobjames from "@/assets/img/testimonials/init_bobjames.webp?no-inline";
import joncphillips from "@/assets/img/testimonials/joncphillips.webp?no-inline";
import mohabbuilds from "@/assets/img/testimonials/mohabbuilds.webp?no-inline";
import notacheetah from "@/assets/img/testimonials/notacheetah.webp?no-inline";
import orcdev from "@/assets/img/testimonials/orcdev.webp?no-inline";
import swamimalode from "@/assets/img/testimonials/swamimalode.webp?no-inline";
import theBestCodes from "@/assets/img/testimonials/the_best_codes.webp?no-inline";
import toolfolio from "@/assets/img/testimonials/toolfolio.webp?no-inline";

/**
 * Real, public posts about Evil Buttons, quoted verbatim. Every entry links to
 * its source; nothing here is written or edited by us. The section stays
 * hidden while the list is empty. Avatars are 108px WebP files (3x their
 * display size) in assets/img/testimonials/.
 */
export type Testimonial = {
  platform: "x" | "github" | "reddit" | "hn" | "bluesky" | "linkedin" | "youtube" | "producthunt" | "blog" | "other";
  name: string;
  handle: string | null;
  avatar: string | null;
  /** Verbatim. Line breaks are kept. */
  text: string;
  url: string;
  /** Shown larger, in a row above the rest. */
  pinned?: boolean;
};

export const testimonials: Testimonial[] = [
  {
    platform: "x",
    name: "evilrabbit",
    handle: "@evilrabbit_",
    avatar: evilrabbit,
    text: "Evil Charts… and now Evil Buttons 🤍",
    url: "https://x.com/evilrabbit_/status/2058222367726580140",
    pinned: true,
  },
  {
    platform: "x",
    name: "OrcDev",
    handle: "@orcdev",
    avatar: orcdev,
    text: "Have to share this awesome open source project: It is called Evil Buttons, inspired by Evil Charts by @legionsdev.\n\nA whole library of crazy buttons. It even supports GPUI.\n\nThe creator, @radiumcoders, is only 16 years old. Go give him a follow, he's cooking 🔥",
    url: "https://x.com/orcdev/status/2121597057878179939",
    pinned: true,
  },
  {
    platform: "x",
    name: "Jon C. Phillips",
    handle: "@joncphillips",
    avatar: joncphillips,
    text: "Man this is cool! evilbuttons.com been clicking buttons for a few minutes and actually enjoying it. Made by @radiumcoders 🔥",
    url: "https://x.com/joncphillips/status/2083611886319181917",
  },
  {
    platform: "x",
    name: "Toolfolio",
    handle: "@toolfolio",
    avatar: toolfolio,
    text: "A Button Component library, unlike any other one 😂\n\nTools You Need to Know - (Day 303)",
    url: "https://x.com/toolfolio/status/2092048212492464564",
  },
  {
    platform: "x",
    name: "Bob⚡James",
    handle: "@init_bobjames",
    avatar: initBobjames,
    text: "that's wild Jay loving your UI elements 🤩 \n\nalso clicked it and there is no undo 🤣",
    url: "https://x.com/init_bobjames/status/2085235206647173314",
  },
  {
    platform: "x",
    name: "Alper Ortac",
    handle: "@alperortac",
    avatar: alperortac,
    text: "GREAT job with this! You did it even better than I had imagined it could look like.",
    url: "https://x.com/alperortac/status/2072998483510931515",
  },
  {
    platform: "x",
    name: "Mohab Abdelkarim",
    handle: "@mohabbuilds",
    avatar: mohabbuilds,
    text: "the button that stares back is unreasonably funny to me",
    url: "https://x.com/mohabbuilds/status/2104229623894811003",
  },
  {
    platform: "x",
    name: "BestCodes",
    handle: "@the_best_codes",
    avatar: theBestCodes,
    text: "Whoever made evilbuttons is super talented 😭",
    url: "https://x.com/the_best_codes/status/2119036606157824153",
  },
  {
    platform: "x",
    name: "Draexon",
    handle: "@draexon_",
    avatar: draexon,
    text: "all designs are so peak vro 🔥🔥 crazy easter eggs",
    url: "https://x.com/draexon_/status/2112195239330840869",
  },
  {
    platform: "x",
    name: "fuko",
    handle: "@notacheetah",
    avatar: notacheetah,
    text: "the slider killed me 🔥🔥🤌",
    url: "https://x.com/notacheetah/status/2121591415155405182",
  },
  {
    platform: "x",
    name: "Swami",
    handle: "@SwamiMalode",
    avatar: swamimalode,
    text: "Woah, I'm going to play with buttons here 👀",
    url: "https://x.com/SwamiMalode/status/2073019061576036708",
  },
];
