"use client";

import { useDialKit } from "dialkit";
import { LikeButton } from "@/components/evil-buttons/like-button";
import { HeartButton } from "@/components/evil-buttons/heart-button";
import { SubscribeButton } from "@/components/evil-buttons/subscribe-button";
import { UpvoteButton } from "@/components/evil-buttons/upvote-button";
import { AddToCartButton } from "@/components/evil-buttons/add-to-cart-button";
import { GetButton } from "@/components/evil-buttons/get-button";
import { SkipAdButton } from "@/components/evil-buttons/skip-ad-button";
import { SendButton } from "@/components/evil-buttons/send-button";
import { CookieButton } from "@/components/evil-buttons/cookie-button";
import { ClapButton } from "@/components/evil-buttons/clap-button";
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

export function GetButtonPreview() {
  const p = useDialKit(
    "GetButton",
    { label: "GET", openLabel: "OPEN", duration: [3200, 800, 8000], resetAfter: [2500, 500, 8000] },
    { id: "get-button" },
  );

  return (
    <LiveProps>
      <GetButton
        label={p.label}
        openLabel={p.openLabel}
        duration={p.duration}
        resetAfter={p.resetAfter}
      />
    </LiveProps>
  );
}

export function SkipAdButtonPreview() {
  const p = useDialKit(
    "SkipAdButton",
    { seconds: [5, 1, 15, 1], ads: [2, 1, 6, 1], moreLabel: "One more ad", resetAfter: [2000, 500, 8000] },
    { id: "skip-ad-button" },
  );

  return (
    <LiveProps>
      <SkipAdButton
        key={`${p.seconds} ${p.ads}`}
        seconds={Math.round(p.seconds)}
        ads={Math.round(p.ads)}
        moreLabel={p.moreLabel}
        resetAfter={p.resetAfter}
      />
    </LiveProps>
  );
}

export function SendButtonPreview() {
  const p = useDialKit(
    "SendButton",
    { label: "Send", ghostedLabel: "Left on read", leaveOnRead: true, resetAfter: [2000, 500, 8000] },
    { id: "send-button" },
  );

  return (
    <LiveProps>
      <SendButton
        label={p.label}
        ghostedLabel={p.ghostedLabel}
        leaveOnRead={p.leaveOnRead}
        resetAfter={p.resetAfter}
      />
    </LiveProps>
  );
}

export function CookieButtonPreview() {
  const p = useDialKit(
    "CookieButton",
    { label: "Accept cookies", acceptedLabel: "We see you now", resetAfter: [3000, 500, 8000] },
    { id: "cookie-button" },
  );

  return (
    <LiveProps>
      <CookieButton label={p.label} acceptedLabel={p.acceptedLabel} resetAfter={p.resetAfter} />
    </LiveProps>
  );
}

export function ClapButtonPreview() {
  const p = useDialKit(
    "ClapButton",
    { count: [1312, 0, 99999, 1], max: [20, 1, 50, 1], soreLabel: "Ow." },
    { id: "clap-button" },
  );

  return (
    <LiveProps>
      <ClapButton count={Math.round(p.count)} max={Math.round(p.max)} soreLabel={p.soreLabel} />
    </LiveProps>
  );
}
