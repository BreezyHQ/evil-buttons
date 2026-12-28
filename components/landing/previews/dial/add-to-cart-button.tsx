"use client";

import { useDialKit } from "dialkit";
import { AddToCartButton } from "@/components/evil-buttons/add-to-cart-button";
import { LiveProps } from "../live-props";

export default function AddToCartButtonPreview() {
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
