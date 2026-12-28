"use client";

import { useDialKit } from "dialkit";
import MoviePassButton, { type MoviePassVariant } from "@/components/evil-buttons/movie-pass";
import { LiveProps } from "../live-props";

export default function MoviePassButtonPreview() {
  const p = useDialKit(
    "MoviePassButton",
    {
      label: "Admit One",
      variant: {
        type: "select",
        options: ["tilt", "snap"],
        default: "tilt",
      },
      stub: { type: "text", default: "", placeholder: "NO. 01" },
      autoReset: true,
      resetDelay: [1800, 300, 5000],
    },
    { id: "movie-pass" },
  );

  return (
    <LiveProps>
      <MoviePassButton
        variant={p.variant as MoviePassVariant}
        stub={p.stub.trim() ? p.stub : undefined}
        resetDelay={p.autoReset ? p.resetDelay : null}
      >
        {p.label}
      </MoviePassButton>
    </LiveProps>
  );
}
