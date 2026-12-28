/**
 * Height of each live preview's controls, so the docs can hold the space while
 * dialkit loads. The arguments are the number of controls, those in folders
 * included, and the number of folders. A wrong or missing entry only costs a
 * small jump when the controls appear.
 */
function height(controls: number, folders = 0) {
  return 24 + controls * 44 + folders * 53;
}

export const DEFAULT_PANEL_HEIGHT = height(4);

/** By registry name. */
export const panelHeights: Record<string, number> = {
  "reveal-button": height(6),
  "neon-button": height(2),
  "ransom-button": height(1),
  "slime-button": height(2),
  "flip-dot-button": height(4),
  "holo-button": height(2),
  "retro-button": height(4),
  "mimic-button": height(3),
  "voodoo-button": height(5, 1),
  "possessed-button": height(2),
  "black-hole-button": height(3),
  "like-button": height(1),
  "heart-button": height(1),
  "subscribe-button": height(2),
  "upvote-button": height(1),
  "add-to-cart-button": height(3),
  "get-button": height(4),
  "skip-ad-button": height(4),
  "send-button": height(4),
  "cookie-button": height(3),
  "clap-button": height(3),
  "command-button": height(4),
  "copy-button": height(6),
  "click-powerup": height(3),
  "dither-button": height(4),
  "hold-button": height(5),
  "demonic-button": height(2),
  "evil-eye-button": height(11, 1),
  "aqua-button": height(2),
  "brutal-button": height(8),
  "chrome-button": height(5),
  "frame-button": height(6),
  "glitch-button": height(8),
  "highlight-button": height(6),
  minimal: height(2),
  "movie-pass": height(5),
  "shiny-button": height(2),
  sticky: height(5),
  "thruster-button": height(3),
  "3d-button": height(1),
  "troll-button": height(6),
  "doubt-button": height(9, 1),
  "slide-to-detonate": height(6),
  "morph-status-button": height(6),
  "cooldown-button": height(8, 1),
  "realistic-switch": height(7),
  "confetti-button": height(11, 1),
  "ash-burst-button": height(13, 1),
  "minecraft-button": height(4),
  "tamper-seal-button": height(4),
  "star-thief-button": height(2),
};
