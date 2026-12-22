"use client";

import { useDialKit } from "dialkit";
import { LikeButton } from "@/components/evil-buttons/like-button";
import { HeartButton } from "@/components/evil-buttons/heart-button";
import { SubscribeButton } from "@/components/evil-buttons/subscribe-button";
import { UpvoteButton } from "@/components/evil-buttons/upvote-button";
import { AddToCartButton } from "@/components/evil-buttons/add-to-cart-button";
import { LiveProps } from "./live-props";

export function LikeButtonPreview() {
  const p = useDialKit("LikeButton", { count: [4269, 0, 99999, 1] }, { id: "like-button" });

  return (
    <LiveProps>
      <LikeButton count={Math.round(p.count)} />
    </LiveProps>
  );
}

export function HeartButtonPreview() {
  const p = useDialKit("HeartButton", { count: [999, 0, 99999, 1] }, { id: "heart-button" });

  return (
    <LiveProps>
      <HeartButton count={Math.round(p.count)} />
    </LiveProps>
  );
}

export function SubscribeButtonPreview() {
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

export function UpvoteButtonPreview() {
  const p = useDialKit("UpvoteButton", { score: [665, -999, 99999, 1] }, { id: "upvote-button" });

  return (
    <LiveProps>
      <UpvoteButton score={Math.round(p.score)} />
    </LiveProps>
  );
}

export function AddToCartButtonPreview() {
  const p = useDialKit(
    "AddToCartButton",
    { label: "Add to cart", addedLabel: "Added", resetAfter: [1600, 0, 5000] },
    { id: "add-to-cart-button" },
  );

  return (
    <LiveProps>
      <AddToCartButton label={p.label} addedLabel={p.addedLabel} resetAfter={p.resetAfter} />
    </LiveProps>
  );
}
