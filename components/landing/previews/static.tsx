"use client";

import { useIsDarkMode } from "@/hooks/use-app-theme";
import { RevealButton } from "@/components/evil-buttons/reveal-button";
import { HoldButton } from "@/components/evil-buttons/hold-button";
import { SlideToDetonate } from "@/components/evil-buttons/slide-to-detonate";
import { BrutalButton } from "@/components/evil-buttons/brutal-button";
import { ConfettiButton } from "@/components/evil-buttons/confetti-button";
import { DemonicButton } from "@/components/evil-buttons/demonic-button";
import { DoubtButton } from "@/components/evil-buttons/doubt-button";
import EvilEyeButton from "@/components/evil-buttons/evil-eye-button";
import { GlitchButton } from "@/components/evil-buttons/glitch-button";
import { MinecraftButton } from "@/components/evil-buttons/minecraft-button";
import { TamperSealButton } from "@/components/evil-buttons/tamper-seal-button";
import { StarThiefButton } from "@/components/evil-buttons/star-thief-button";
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
import { MimicButton } from "@/components/evil-buttons/mimic-button";
import { VoodooButton } from "@/components/evil-buttons/voodoo-button";
import { FlatlineButton } from "@/components/evil-buttons/flatline-button";
import { PossessedButton } from "@/components/evil-buttons/possessed-button";
import { BlackHoleButton } from "@/components/evil-buttons/black-hole-button";
import { NeonButton } from "@/components/evil-buttons/neon-button";
import { RansomButton } from "@/components/evil-buttons/ransom-button";
import { SlimeButton } from "@/components/evil-buttons/slime-button";
import { FlipDotButton } from "@/components/evil-buttons/flip-dot-button";
import { HoloButton } from "@/components/evil-buttons/holo-button";
import { RetroButton } from "@/components/evil-buttons/retro-button";
import { RealisticSwitch } from "@/components/evil-buttons/realistic-switch";
import TrollButton from "@/components/evil-buttons/troll-button";
import { CooldownButton } from "@/components/evil-buttons/cooldown-button";
import { MorphStatusButton } from "@/components/evil-buttons/morph-status-button";
import DitherButton from "@/components/evil-buttons/dither-button";
import { AquaButton } from "@/components/evil-buttons/aqua-button";
import { FrameButton } from "@/components/evil-buttons/frame-button";
import { HighlightButton } from "@/components/evil-buttons/highlight-button";
import { AshBurstButton } from "@/components/evil-buttons/ash-burst-button";
import { CommandButton } from "@/components/evil-buttons/command-button";
import { CopyButton } from "@/components/evil-buttons/copy-button";
import { ClickPowerUp } from "@/components/evil-buttons/click-powerup";
import ChromeButton from "@/components/evil-buttons/chrome-button";
import MinimalButton from "@/components/evil-buttons/minimal";
import MoviePassButton from "@/components/evil-buttons/movie-pass";
import ShinyButton from "@/components/evil-buttons/shiny-button";
import StickyButton from "@/components/evil-buttons/sticky";
import ThrusterButton from "@/components/evil-buttons/thruster-button";
import { ThreeDButton } from "@/components/evil-buttons/3d-button";
import { DeferredWebGLPreview } from "./shared";
import { themeColors } from "./theme";

export function StaticRevealButtonPreview() {
  return (
    <RevealButton
      label="Reveal"
      hiddenLabel="Hidden"
      maskedValue="•••• •••• ••••"
      secret="sk_live_••••_9xQ4"
      revealMode="hold"
    />
  );
}

export function StaticHoldButtonPreview() {
  return (
    <HoldButton
      label="Hold to delete"
      holdingLabel="Keep holding…"
      successLabel="Deleted"
      duration={1500}
      resetAfter={1400}
    />
  );
}

export function StaticSlideToDetonatePreview() {
  return (
    <SlideToDetonate
      label="Slide to detonate"
      threshold={0.9}
      resistance={0.35}
      smoothness={0.4}
      resetAfter={1600}
    />
  );
}

export function StaticDoubtButtonPreview() {
  return (
    <DoubtButton
      label="Delete everything"
      successLabel="Too late."
      resetAfter={1600}
    />
  );
}


export function StaticCooldownButtonPreview() {
  return (
    <CooldownButton label="Send it" cooldown={3000} showCountdown />
  );
}

export function StaticMorphStatusButtonPreview() {
  return (
    <MorphStatusButton
      label="Save changes"
      loadingLabel="Working…"
      successLabel="Done"
      errorLabel="It broke. Your fault."
      resetAfter={1800}
      onClick={() => new Promise((resolve) => setTimeout(resolve, 1200))}
    />
  );
}

export function StaticBrutalButtonPreview() {
  const isDark = useIsDarkMode();
  const colors = isDark ? themeColors.dark : themeColors.light;

  return (
    <BrutalButton
      color={colors.background}
      textColor={colors.foreground}
      borderColor={colors.foreground}
      shadowColor={colors.foreground}
      hasBorder
      hasShadow
      radius={0}
    >
      Click Me
    </BrutalButton>
  );
}

export function StaticDitherButtonPreview() {
  const isDark = useIsDarkMode();

  return (
    <DitherButton
      ditherColor={isDark ? "#a3a3a3" : "#737373"}
      ditherOpacity={1}
      ditherSize={4}
    >
      Run It
    </DitherButton>
  );
}

export function StaticGlitchButtonPreview() {
  const isDark = useIsDarkMode();

  return (
    <GlitchButton
      glitchInterval={3500}
      glitchDuration={450}
      colors={[isDark ? "#ef4444" : "#dc2626", isDark ? "#22d3ee" : "#0891b2"]}
      intensity={1}
      trigger="hover"
      scanlines
    >
      Launch
    </GlitchButton>
  );
}

export function StaticEvilEyeButtonPreview() {
  return (
    <DeferredWebGLPreview label="I see you">
      <EvilEyeButton>I see you</EvilEyeButton>
    </DeferredWebGLPreview>
  );
}

export function StaticAquaButtonPreview() {
  return <AquaButton variant="primary">Deploy Doom</AquaButton>;
}

export function StaticFrameButtonPreview() {
  return (
    <FrameButton>Deploy</FrameButton>
  );
}

export function StaticHighlightButtonPreview() {
  return <HighlightButton>Send</HighlightButton>;
}

export function StaticConfettiButtonPreview() {
  return (
    <ConfettiButton
      label="Celebrate"
      particleCount={80}
      spread={64}
      startVelocity={32}
    />
  );
}

export function StaticAshBurstButtonPreview() {
  return (
    <AshBurstButton
      label="Delete"
      particleCount={80}
      spread={110}
      startVelocity={42}
    />
  );
}


export function StaticCommandButtonPreview() {
  return (
    <CommandButton shortcut="mod+s" showShortcut preventDefault>
      Save
    </CommandButton>
  );
}

export function StaticCopyButtonPreview() {
  return (
    <CopyButton
      value="npx evil-buttons@latest init"
      copyLabel="Copy"
      copiedLabel="Copied"
      timeout={1500}
    />
  );
}

export function StaticClickPowerUpPreview() {
  return <ClickPowerUp tapDuration={500}>Doom</ClickPowerUp>;
}

export function StaticRealisticSwitchPreview() {
  return <RealisticSwitch size="lg" />;
}

export function StaticDemonicButtonPreview() {
  return <DemonicButton label="Corrupt the World" />;
}

export function StaticChromeButtonPreview() {
  return (
    <DeferredWebGLPreview label="Continue">
      <ChromeButton>Continue</ChromeButton>
    </DeferredWebGLPreview>
  );
}


export function StaticMinimalButtonPreview() {
  return <MinimalButton>Apply</MinimalButton>;
}

export function StaticMoviePassButtonPreview() {
  return <MoviePassButton>Admit One</MoviePassButton>;
}

export function StaticShinyButtonPreview() {
  return <ShinyButton>Search</ShinyButton>;
}

export function StaticStickyButtonPreview() {
  return <StickyButton>Try to Click</StickyButton>;
}

export function StaticThrusterButtonPreview() {
  // The card scales its preview, so give the craft a fixed-size playground.
  return (
    <div className="relative h-60 w-88">
      <ThrusterButton>Liftoff</ThrusterButton>
    </div>
  );
}

export function StaticThreeDButtonPreview() {
  return <ThreeDButton>Continue</ThreeDButton>;
}

export function StaticTrollButtonPreview() {
  return <TrollButton>Click Me</TrollButton>;
}

export function StaticMinecraftButtonPreview() {
  return <MinecraftButton>Singleplayer</MinecraftButton>;
}

export function StaticTamperSealButtonPreview() {
  return <TamperSealButton>Delete project</TamperSealButton>;
}

export function StaticStarThiefButtonPreview() {
  return <StarThiefButton count={4269} />;
}

export function StaticLikeButtonPreview() {
  return <LikeButton count={4269} />;
}

export function StaticHeartButtonPreview() {
  return <HeartButton count={999} />;
}

export function StaticSubscribeButtonPreview() {
  return <SubscribeButton />;
}

export function StaticUpvoteButtonPreview() {
  return <UpvoteButton score={665} />;
}

export function StaticAddToCartButtonPreview() {
  return <AddToCartButton />;
}

export function StaticGetButtonPreview() {
  return <GetButton resetAfter={2500} />;
}

export function StaticSkipAdButtonPreview() {
  return <SkipAdButton resetAfter={2000} />;
}

export function StaticSendButtonPreview() {
  return <SendButton />;
}

export function StaticCookieButtonPreview() {
  return <CookieButton resetAfter={3000} />;
}

export function StaticClapButtonPreview() {
  return <ClapButton count={1312} max={20} />;
}

export function StaticMimicButtonPreview() {
  return <MimicButton />;
}

export function StaticVoodooButtonPreview() {
  return <VoodooButton />;
}

export function StaticFlatlineButtonPreview() {
  return <FlatlineButton />;
}

export function StaticPossessedButtonPreview() {
  return <PossessedButton />;
}

export function StaticBlackHoleButtonPreview() {
  return <BlackHoleButton />;
}

export function StaticNeonButtonPreview() {
  return <NeonButton />;
}

export function StaticRansomButtonPreview() {
  return <RansomButton />;
}

export function StaticSlimeButtonPreview() {
  return <SlimeButton />;
}

export function StaticFlipDotButtonPreview() {
  return <FlipDotButton />;
}

export function StaticHoloButtonPreview() {
  return <HoloButton />;
}

export function StaticRetroButtonPreview() {
  return <RetroButton />;
}
