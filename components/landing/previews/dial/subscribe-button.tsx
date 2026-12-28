"use client";

import { useDialKit } from "dialkit";
import { SubscribeButton } from "@/components/evil-buttons/subscribe-button";
import { LiveProps } from "../live-props";

export default function SubscribeButtonPreview() {
  const p = useDialKit(
    "SubscribeButton",
    { label: "Subscribe", subscribedLabel: "Subscribed" },
    { id: "subscribe-button" },
  );

  return (
    <LiveProps>
      <SubscribeButton label={p.label} subscribedLabel={p.subscribedLabel} />
    </LiveProps>
  );
}
