import type { DialConfig } from "dialkit";
import { colorFolder, listFolder, themeColors } from "@/components/landing/previews/theme";

/**
 * DialKit configs for the GPUI live previews, keyed by docs slug. Keys are the
 * React prop names (same panel as evilbuttons.com); the gallery's `"live"`
 * demo maps each one onto the Rust builder method.
 */
export type GpuiDial = {
  /** Component name shown on the panel and used in the copied prompt. */
  name: string;
  /** DialKit panel id. */
  id: string;
  config: DialConfig | ((isDark: boolean) => DialConfig);
};

export const gpuiDials: Record<string, GpuiDial> = {
  "minimal-button": {
    name: "MinimalButton",
    id: "minimal",
    config: { label: "Apply", arrow: true },
  },
  "brutal-button": {
    name: "BrutalButton",
    id: "brutal-button-v2",
    config: (isDark) => {
      const colors = isDark ? themeColors.dark : themeColors.light;
      return {
        label: "Click Me",
        color: colors.background,
        textColor: colors.foreground,
        borderColor: colors.foreground,
        shadowColor: colors.foreground,
        hasBorder: true,
        hasShadow: true,
        radius: [0, 0, 24],
      };
    },
  },
  "shiny-button": {
    name: "ShinyButton",
    id: "shiny-button",
    config: { label: "Search", shineDuration: [650, 200, 2000] },
  },
  "hold-button": {
    name: "HoldButton",
    id: "hold-button",
    config: {
      label: "Hold to delete",
      holdingLabel: "Keep holding…",
      successLabel: "Deleted",
      duration: [1500, 500, 5000],
      resetAfter: [1400, 0, 5000],
    },
  },
  "copy-button": {
    name: "CopyButton",
    id: "copy-button",
    config: {
      value: "cargo add evilbuttons",
      copyLabel: "Copy",
      copiedLabel: "Copied",
      timeout: [1500, 500, 5000],
      showValue: true,
    },
  },
  "chrome-button": {
    name: "ChromeButton",
    id: "chrome-button",
    config: {
      label: "Continue",
      tone: { type: "select", options: ["auto", "dark", "light"], default: "auto" },
      size: { type: "select", options: ["default", "sm"], default: "default" },
      speed: [1, 0.2, 3],
      interactive: true,
    },
  },
  "click-power-up": {
    name: "ClickPowerUp",
    id: "click-powerup",
    config: {
      label: "Doom",
      tapDuration: [500, 200, 2000],
      accentColor: { type: "color", default: "#2CD4BD" },
    },
  },
  "sticky-button": {
    name: "StickyButton",
    id: "sticky",
    config: {
      label: "Try to Click",
      radius: [120, 0, 300],
      strength: [0.45, 0, 1],
      parallax: [0.35, 0, 1],
      tilt: [8, 0, 20],
    },
  },
  "confetti-button": {
    name: "ConfettiButton",
    id: "confetti-button",
    config: () => ({
      label: "Celebrate",
      particleCount: [80, 20, 300],
      spread: [64, 20, 180],
      startVelocity: [32, 10, 80],
      icon: true,
      colors: colorFolder(["#fafafa", "#d4d4d4", "#a3a3a3", "#93c5fd", "#c4b5fd", "#fcd34d"]),
    }),
  },
  "ash-burst-button": {
    name: "AshBurstButton",
    id: "ash-burst-button",
    config: () => ({
      label: "Delete",
      particleCount: [80, 24, 180],
      spread: [110, 50, 180],
      startVelocity: [42, 20, 90],
      icon: true,
      colors: colorFolder(["#171717", "#262626", "#404040", "#525252", "#737373", "#a3a3a3", "#b91c1c", "#f97316"]),
    }),
  },
  "slide-to-detonate": {
    name: "SlideToDetonate",
    id: "slide-to-detonate",
    config: {
      label: "Slide to detonate",
      threshold: [0.9, 0.5, 1, 0.01],
      resistance: [0.35, 0, 1, 0.05],
      smoothness: [0.4, 0, 1, 0.05],
      variant: { type: "select", options: ["auto", "dark", "light"], default: "auto" },
      resetAfter: [1600, 0, 5000],
    },
  },
  "star-thief-button": {
    name: "StarThiefButton",
    id: "star-thief-button",
    config: { label: "Star on GitHub", count: [4269, 0, 99999, 1] },
  },
  "tamper-seal-button": {
    name: "TamperSealButton",
    id: "tamper-seal-button",
    config: {
      label: "Delete project",
      sealLabel: "Peel to unlock",
      tearThreshold: [0.4, 0.2, 0.75, 0.05],
      resealAfter: [1600, 0, 5000],
    },
  },
  "minecraft-button": {
    name: "MinecraftButton",
    id: "minecraft-button",
    config: { label: "Singleplayer", tapsPerStage: [5, 1, 10], stages: [4, 2, 8] },
  },
  "morph-status-button": {
    name: "MorphStatusButton",
    id: "morph-status-button",
    config: {
      label: "Save changes",
      loadingLabel: "Working…",
      successLabel: "Done",
      errorLabel: "It broke. Your fault.",
      resetAfter: [1800, 0, 5000],
      status: {
        type: "select",
        options: [{ value: "auto", label: "Auto (click)" }, "idle", "loading", "success", "error"],
        default: "auto",
      },
    },
  },
  "realistic-switch": {
    name: "RealisticSwitch",
    id: "realistic-switch",
    config: {
      color: { type: "color", default: "#e1261c" },
      markColor: { type: "color", default: "#ffffff" },
      tone: { type: "select", options: ["auto", "light", "dark"], default: "auto" },
      illuminated: true,
      defaultChecked: false,
      size: { type: "select", options: ["sm", "default", "lg"], default: "lg" },
    },
  },
  "reveal-button": {
    name: "RevealButton",
    id: "reveal-button",
    config: {
      label: "Reveal",
      hiddenLabel: "Hidden",
      maskedValue: "•••• •••• ••••",
      secret: "sk_live_••••_9xQ4",
      revealMode: { type: "select", options: ["hold", "toggle"], default: "hold" },
      variant: { type: "select", options: ["auto", "dark", "light"], default: "auto" },
    },
  },
  "doubt-button": {
    name: "DoubtButton",
    id: "doubt-button",
    config: {
      label: "Delete everything",
      successLabel: "Too late.",
      resetAfter: [1600, 0, 5000],
      confirmations: listFolder([
        "Are you sure?",
        "Really, truly sure?",
        "There is no undo. Still?",
        "Think of the consequences.",
        "I am obligated to ask again.",
        "Last chance. Absolutely certain?",
      ]),
    },
  },
  "command-button": {
    name: "CommandButton",
    id: "command-button",
    config: { label: "Save", shortcut: "mod+s", showShortcut: true, preventDefault: true },
  },
  "highlight-button": {
    name: "HighlightButton",
    id: "highlight-button-v3",
    config: {
      label: "Send",
      variant: { type: "select", options: ["default", "secondary", "outline"], default: "default" },
      highlightSize: [90, 30, 200],
      customColors: false,
      highlightColor: { type: "color", default: "#a3a3a3" },
      borderColor: { type: "color", default: "#e5e5e5" },
    },
  },
  "thruster-button": {
    name: "ThrusterButton",
    id: "thruster-button",
    config: { label: "Liftoff", thrust: [3200, 400, 8000], tilt: [10, 0, 30] },
  },
  "evil-eye-button": {
    name: "EvilEyeButton",
    id: "evil-eye-button-v3",
    config: () => ({
      label: "I see you",
      blink: true,
      eye: {
        eyeColor: "#ff6f37",
        intensity: [1.3, 0, 3, 0.01],
        pupilSize: [0.62, 0, 1, 0.01],
        irisWidth: [0.22, 0, 1, 0.01],
        glowIntensity: [0.5, 0, 1, 0.01],
        scale: [1.7, 0.6, 3, 0.01],
        noiseScale: [0.8, 0, 2, 0.01],
        pupilFollow: [0.8, 0, 1, 0.01],
        flameSpeed: [0.8, 0, 2, 0.01],
      },
    }),
  },
  "aqua-button": {
    name: "AquaButton",
    id: "aqua-button",
    config: { label: "Deploy Doom", variant: { type: "select", options: ["primary", "secondary"], default: "primary" } },
  },
  "frame-button": {
    name: "FrameButton",
    id: "frame-button",
    config: {
      label: "Deploy",
      variant: { type: "select", options: ["default", "secondary", "outline"], default: "default" },
      glow: false,
      size: [14, 6, 32],
      offset: [6, 0, 20, 0.5],
      hoverOffset: [5, 0, 20, 0.5],
    },
  },
  "cooldown-button": {
    name: "CooldownButton",
    id: "cooldown-button",
    config: {
      label: "Send it",
      cooldown: [3000, 1000, 10000],
      showCountdown: true,
      taunts: listFolder(["Patience.", "Again? Wait.", "Not so fast.", "Cool it.", "Hold your horses."]),
    },
  },
  "troll-button": {
    name: "TrollButton",
    id: "troll-button",
    config: {
      label: "Click Me",
      surrenderLabel: "Fine, click me",
      giveUpAfter: [3500, 1000, 10000],
      fleeRadius: [56, 16, 160],
      range: [140, 40, 300],
      resetAfter: [1500, 0, 5000],
    },
  },
  "like-button": {
    name: "LikeButton",
    id: "like-button",
    config: { count: [4269, 0, 99999, 1] },
  },
  "heart-button": {
    name: "HeartButton",
    id: "heart-button",
    config: { count: [999, 0, 99999, 1] },
  },
  "subscribe-button": {
    name: "SubscribeButton",
    id: "subscribe-button",
    config: { label: "Subscribe", subscribedLabel: "Subscribed" },
  },
  "upvote-button": {
    name: "UpvoteButton",
    id: "upvote-button",
    config: { score: [665, -999, 99999, 1] },
  },
  "add-to-cart-button": {
    name: "AddToCartButton",
    id: "add-to-cart-button",
    config: { label: "Add to cart", addedLabel: "Added", resetAfter: [1600, 0, 5000] },
  },
  "get-button": {
    name: "GetButton",
    id: "get-button",
    config: { label: "GET", openLabel: "OPEN", duration: [3200, 800, 8000], resetAfter: [2500, 500, 8000] },
  },
  "skip-ad-button": {
    name: "SkipAdButton",
    id: "skip-ad-button",
    config: { seconds: [5, 1, 15, 1], ads: [2, 1, 6, 1], moreLabel: "One more ad", resetAfter: [2000, 500, 8000] },
  },
  "send-button": {
    name: "SendButton",
    id: "send-button",
    config: { label: "Send", ghostedLabel: "Left on read", leaveOnRead: true, resetAfter: [2000, 500, 8000] },
  },
  "cookie-button": {
    name: "CookieButton",
    id: "cookie-button",
    config: { label: "Accept cookies", acceptedLabel: "We see you now", resetAfter: [3000, 500, 8000] },
  },
  "clap-button": {
    name: "ClapButton",
    id: "clap-button",
    config: { count: [1312, 0, 99999, 1], max: [20, 1, 50, 1], soreLabel: "Ow." },
  },
  "mimic-button": {
    name: "MimicButton",
    id: "mimic-button",
    config: { label: "Just a button", fedLabel: "Delicious", resetAfter: [1600, 0, 5000] },
  },
  "voodoo-button": {
    name: "VoodooButton",
    id: "voodoo-button",
    config: {
      cursedLabel: "Cursed",
      resetAfter: [1800, 500, 5000],
      labels: listFolder(["Stick a pin in it", "Ow.", "Please stop."]),
    },
  },
  "possessed-button": {
    name: "PossessedButton",
    id: "possessed-button",
    config: { label: "Perfectly normal", holdFor: [1100, 300, 5000] },
  },
  "black-hole-button": {
    name: "BlackHoleButton",
    id: "black-hole-button",
    config: { label: "Delete forever", goneLabel: "Gone", resetAfter: [1500, 300, 5000] },
  },
  "neon-button": {
    name: "NeonButton",
    id: "neon-button",
    config: { label: "HELLO", color: "#ff2d55" },
  },
  "ransom-button": {
    name: "RansomButton",
    id: "ransom-button",
    config: { label: "Pay up" },
  },
  "slime-button": {
    name: "SlimeButton",
    id: "slime-button",
    config: { label: "Touch it", color: "#7ed321" },
  },
  "flip-dot-button": {
    name: "FlipDotButton",
    id: "flip-dot-button",
    config: { label: "Don't", pressedLabel: "\u2620boo\u2620", dotSize: [4, 3, 7, 1], holdFor: [1500, 300, 5000] },
  },
  "holo-button": {
    name: "HoloButton",
    id: "holo-button",
    config: { label: "Authentic", tilt: [14, 0, 40, 1] },
  },
  "retro-button": {
    name: "RetroButton",
    id: "retro-button",
    config: {
      label: "Shut down...",
      hungLabel: "Not responding",
      crashLabel: "Fatal exception 0E",
      crashes: true,
    },
  },
};
