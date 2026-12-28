"use client";

import { useDialKit } from "dialkit";
import { MorphStatusButton } from "@/components/evil-buttons/morph-status-button";
import { LiveProps } from "../live-props";

export default function MorphStatusButtonPreview() {
  const p = useDialKit(
    "MorphStatusButton",
    {
      label: "Save changes",
      loadingLabel: "Working…",
      successLabel: "Done",
      errorLabel: "It broke. Your fault.",
      resetAfter: [1800, 0, 5000],
      status: {
        type: "select",
        options: [
          { value: "auto", label: "Auto (click)" },
          "idle",
          "loading",
          "success",
          "error",
        ],
        default: "auto",
      },
    },
    { id: "morph-status-button" },
  );

  return (
    <LiveProps>
      <MorphStatusButton
        label={p.label}
        loadingLabel={p.loadingLabel}
        successLabel={p.successLabel}
        errorLabel={p.errorLabel}
        resetAfter={p.resetAfter}
        status={
          p.status === "auto"
            ? undefined
            : (p.status as "idle" | "loading" | "success" | "error")
        }
        onClick={() => new Promise((resolve) => setTimeout(resolve, 1200))}
      />
    </LiveProps>
  );
}
