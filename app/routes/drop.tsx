import { createFileRoute } from "@tanstack/react-router";
import { DropTrap } from "@/components/landing/drop-trap";
import { HeroSection } from "@/components/landing/hero-section";
import { createPageHead } from "@/lib/seo";

export const Route = createFileRoute("/drop")({
  head: () => createPageHead({ title: "Drop", path: "/drop", index: false }),
  component: DropPage,
});

function DropPage() {
  return (
    <>
      <DropTrap />
      <HeroSection trapped />
    </>
  );
}
