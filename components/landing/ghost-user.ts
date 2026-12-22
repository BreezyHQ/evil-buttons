import { createAgent } from "@ui-sdk/react/agent";

/**
 * A pretend visitor for the landing carousel. The buttons are built on UI SDK,
 * so the ghost uses UI SDK's agent bridge the way an AI agent would: it reads
 * the featured card with `snapshot()` to see what can be pressed, glides the
 * cursor there, and presses it through the component's own API with `act()`.
 * When a press brings new buttons onto the card (Minecraft's dropped item),
 * it goes after those too, and a button that answers with a question ("Are
 * you sure?") gets confirmed.
 *
 * The bridge can press but not hover or hold, so the ghost still sends pointer
 * events for those: hover glows, the press-down look, hold-to-confirm and
 * pupil tracking. They carry `isTrusted: false`, which is how the carousel
 * tells the ghost from the real user. CSS `:hover` never matches a synthetic
 * pointer, so only effects driven by JS events show.
 */

/** The accessible name of the featured card's region; steps use it as a place. */
export const FEATURED_LABEL = "Featured button";

type Agent = ReturnType<typeof createAgent>;
let agent: Agent | null = null;

/** One bridge for the page, created on first use in the browser. */
function getAgent() {
  agent ??= createAgent();
  return agent;
}

/** Whitespace-collapsed, lowercased, for matching the bridge's labels. */
function norm(text: string | null | undefined) {
  return (text ?? "").replace(/\s+/g, " ").trim().toLowerCase();
}

function accessibleName(element: Element) {
  return norm(element.getAttribute("aria-label") ?? (element as HTMLElement).innerText);
}

export type GhostDemo =
  | { kind: "tap" }
  | { kind: "hold"; ms: number }
  /** Hover and wander over the button without pressing it. */
  | { kind: "hover"; ms: number }
  /**
   * Grab the element matching `grab`, pull it by `by(element)` px over `ms`,
   * and let go. With `thenPress`, press the card's button afterwards.
   */
  | {
      kind: "drag";
      grab: string;
      by: (element: Element) => { dx: number; dy: number };
      ms: number;
      thenPress?: boolean;
    };

/**
 * How the ghost uses each button. Anything not listed gets a tap. CopyButton
 * is only hovered: a clipboard write needs a real click.
 */
const demos: Record<string, GhostDemo> = {
  "hold-button": { kind: "hold", ms: 1800 },
  "demonic-button": { kind: "hold", ms: 2500 },
  "reveal-button": { kind: "hold", ms: 1400 },
  "thruster-button": { kind: "hold", ms: 1200 },
  "copy-button": { kind: "hover", ms: 1200 },
  // Pinch the dog-ear and peel it off down and to the left, then press the
  // unlocked button.
  "tamper-seal-button": {
    kind: "drag",
    grab: "[data-seal-tab]",
    by: () => ({ dx: -170, dy: 64 }),
    ms: 1100,
    thenPress: true,
  },
  // Drag the handle 60% of the way and let go: short of the 90% threshold, so
  // it snaps back instead of detonating the page.
  "slide-to-detonate": {
    kind: "drag",
    grab: '[role="slider"]',
    by: (handle) => {
      const track = handle.parentElement?.getBoundingClientRect();
      const own = handle.getBoundingClientRect();
      return { dx: track ? (track.width - own.width) * 0.6 : 120, dy: 0 };
    },
    ms: 1000,
  },
  "troll-button": { kind: "hover", ms: 1800 },
  "evil-eye-button": { kind: "hover", ms: 1600 },
  sticky: { kind: "hover", ms: 1400 },
};

export function ghostDemo(registryName: string): GhostDemo {
  return demos[registryName] ?? { kind: "tap" };
}

/** Never collides with a real pointer's id. */
const POINTER_ID = 7331;

const TARGET =
  '[data-slot="button"], button, [role="button"], [role="switch"], [role="slider"], a, input';

/** How many follow-up buttons a press may lead the ghost to. */
const MAX_FOLLOW_UPS = 2;

type Point = { x: number; y: number };

function sleep(ms: number, signal: AbortSignal) {
  return new Promise<void>((resolve, reject) => {
    if (signal.aborted) return reject(signal.reason);
    const timeout = window.setTimeout(resolve, ms);
    signal.addEventListener(
      "abort",
      () => {
        window.clearTimeout(timeout);
        reject(signal.reason);
      },
      { once: true },
    );
  });
}

function nextFrame(signal: AbortSignal) {
  return new Promise<number>((resolve, reject) => {
    if (signal.aborted) return reject(signal.reason);
    const frame = requestAnimationFrame(resolve);
    signal.addEventListener(
      "abort",
      () => {
        cancelAnimationFrame(frame);
        reject(signal.reason);
      },
      { once: true },
    );
  });
}

const easeInOut = (t: number) =>
  t < 0.5 ? 4 * t * t * t : 1 - (-2 * t + 2) ** 3 / 2;

function center(element: Element): Point {
  const rect = element.getBoundingClientRect();
  return { x: rect.left + rect.width / 2, y: rect.top + rect.height / 2 };
}

/** The elements from `element` up to, but not including, `stage`. */
function chain(element: Element | null, stage: Element) {
  const elements: Element[] = [];
  for (let node = element; node && node !== stage; node = node.parentElement) {
    elements.push(node);
  }
  return elements;
}

export class GhostUser {
  /** Last position, in viewport coordinates. */
  private point: Point | null = null;
  /** Where the region was when `point` was set, to follow it when the page scrolls. */
  private origin: Point | null = null;
  private hovered: Element | null = null;
  private pressed: Element | null = null;
  private patched: Element[] = [];

  constructor(
    private cursor: HTMLElement,
    private region: HTMLElement,
  ) {}

  /** Plays one demo on the button inside `stage`. Rejects when aborted. */
  async run(stage: HTMLElement, demo: GhostDemo, signal: AbortSignal) {
    try {
      const target =
        (demo.kind === "drag" ? stage.querySelector(demo.grab) : null) ??
        stage.querySelector(TARGET) ??
        stage.firstElementChild;
      if (!target) return;

      if (!this.point) {
        const rect = stage.getBoundingClientRect();
        this.point = { x: rect.right - 24, y: rect.bottom + 8 };
        this.place(stage);
      }
      this.show(true);

      // Aim a little off-center, the way a hand does.
      const aim = () => {
        const c = center(target);
        return { x: c.x + 6, y: c.y + 4 };
      };
      await this.moveTo(aim, 700, stage, signal);

      if (demo.kind === "hover") {
        const start = performance.now();
        while (performance.now() - start < demo.ms) {
          const t = (performance.now() - start) / 1000;
          const c = center(target);
          this.point = {
            x: c.x + Math.sin(t * 3.1) * 26,
            y: c.y + Math.sin(t * 4.7) * 9,
          };
          this.place(stage);
          await nextFrame(signal);
        }
      } else if (demo.kind === "drag") {
        await sleep(280, signal);
        this.down(stage, target);
        await sleep(160, signal);
        const start = this.point ?? center(target);
        const { dx, dy } = demo.by(target);
        await this.moveTo(() => ({ x: start.x + dx, y: start.y + dy }), demo.ms, stage, signal);
        await sleep(220, signal);
        this.up(stage, false);
        if (demo.thenPress) {
          await sleep(900, signal);
          const button = stage.querySelector('[data-slot="button"]');
          if (button) {
            await this.moveTo(() => center(button), 620, stage, signal);
            await sleep(260, signal);
            await this.press(button, stage, signal);
          }
        }
      } else if (demo.kind === "hold") {
        await sleep(320, signal);
        this.down(stage, target);
        await sleep(demo.ms, signal);
        this.up(stage, true);
      } else {
        await sleep(320, signal);
        let next: Element | null = target;
        for (let hop = 0; next && hop <= MAX_FOLLOW_UPS; hop++) {
          if (hop > 0) {
            const element = next;
            await sleep(450, signal);
            await this.moveTo(() => center(element), 560, stage, signal);
            await sleep(260, signal);
          }
          next = await this.press(next, stage, signal);
        }
      }

      await sleep(420, signal);
      // Step back off the button so its hover state releases.
      const rest = this.point ?? aim();
      await this.moveTo(
        () => ({ x: rest.x + 70, y: rest.y + 56 }),
        520,
        stage,
        signal,
      );
    } catch (error) {
      this.reset(stage);
      throw error;
    }
  }

  /**
   * Presses `target` the way an agent would: the pointer goes down and up for
   * the look of it, then the bridge presses the button through its API. Falls
   * back to a plain synthetic click for anything the bridge doesn't know.
   * Returns a button the press brought onto the card, if any.
   */
  private async press(target: Element, stage: HTMLElement, signal: AbortSignal) {
    this.down(stage, target);
    await sleep(120, signal);
    this.up(stage, false);

    const name = accessibleName(target);
    const known = getAgent()
      .snapshot()
      .some((entry) => entry.component === "button" && norm(entry.label) === name);
    const before = new Set(stage.querySelectorAll('[data-slot="button"]'));
    let pressed = false;
    if (known && name) {
      const result = await getAgent().act(
        { steps: [{ ref: `${FEATURED_LABEL} > ${name}`, action: "press" }] },
        { signal },
      );
      pressed = result.ok;
    }
    if (!pressed) {
      target.dispatchEvent(new MouseEvent("click", { ...this.init(), detail: 1 }));
    }

    // Give the press a moment to render what it brings, then look for it: a
    // new button on the card, or this one asking a question ("Are you
    // sure?"), which gets an answer.
    await sleep(300, signal);
    const appeared = [...stage.querySelectorAll('[data-slot="button"]')].find(
      (element) => !before.has(element) && element.isConnected,
    );
    if (appeared) return appeared;
    const now = accessibleName(target);
    return target.isConnected && now !== name && now.endsWith("?") ? target : null;
  }

  /** Releases anything held and moves the pointer out, then hides. */
  reset(stage: HTMLElement) {
    if (this.pressed) this.up(stage, false);
    this.hover(null, stage);
    this.show(false);
  }

  private show(visible: boolean) {
    this.cursor.style.opacity = visible ? "1" : "0";
  }

  private async moveTo(
    to: () => Point,
    duration: number,
    stage: HTMLElement,
    signal: AbortSignal,
  ) {
    this.follow();
    const from = this.point ?? to();
    const home = this.origin;
    const start = performance.now();
    for (;;) {
      const t = Math.min((performance.now() - start) / duration, 1);
      const k = easeInOut(t);
      const end = to();
      const box = this.region.getBoundingClientRect();
      const base = {
        x: from.x + (home ? box.left - home.x : 0),
        y: from.y + (home ? box.top - home.y : 0),
      };
      // A slight arc instead of a ruler-straight line.
      const bow = Math.sin(Math.PI * t) * 0.12;
      const dx = end.x - base.x;
      const dy = end.y - base.y;
      this.point = {
        x: base.x + dx * k - dy * bow,
        y: base.y + dy * k + dx * bow,
      };
      this.place(stage);
      if (t === 1) return;
      await nextFrame(signal);
    }
  }

  /** Moves `point` by however far the page has scrolled since it was set. */
  private follow() {
    const box = this.region.getBoundingClientRect();
    if (this.point && this.origin) {
      this.point = {
        x: this.point.x + box.left - this.origin.x,
        y: this.point.y + box.top - this.origin.y,
      };
    }
    this.origin = { x: box.left, y: box.top };
  }

  /** Draws the cursor at `point` and sends the move to whatever is under it. */
  private place(stage: HTMLElement) {
    if (!this.point) return;
    const { x, y } = this.point;
    const box = this.region.getBoundingClientRect();
    this.origin = { x: box.left, y: box.top };
    this.cursor.style.transform = `translate(${x - box.left}px, ${y - box.top}px)`;

    const hit = document.elementFromPoint(x, y);
    this.hover(hit && stage.contains(hit) && hit !== stage ? hit : null, stage);
    if (this.pressed?.isConnected) {
      // Pointer capture, emulated: moves go to what was pressed, even when the
      // cursor outruns it, as a drag does.
      this.send(this.pressed, "pointermove", { buttons: 1 });
    } else if (this.hovered) {
      this.send(this.hovered, "pointermove", { buttons: 0 });
    }
  }

  /** Moves hover to `next`, firing over/out and enter/leave like a mouse. */
  private hover(next: Element | null, stage: HTMLElement) {
    const prev = this.hovered;
    if (prev === next) return;
    this.hovered = next;
    // Entering from, or leaving to, nothing counts as the stage, so React's
    // enter/leave emulation stops there instead of reaching the carousel.
    const prevChain = chain(prev, stage);
    const nextChain = chain(next, stage);
    if (prev) {
      this.send(prev, "pointerout", { relatedTarget: next ?? stage });
      for (const element of prevChain) {
        if (!nextChain.includes(element)) {
          this.send(element, "pointerleave", { relatedTarget: next ?? stage });
        }
      }
    }
    if (next) {
      this.send(next, "pointerover", { relatedTarget: prev ?? stage });
      for (const element of [...nextChain].reverse()) {
        if (!prevChain.includes(element)) {
          this.send(element, "pointerenter", { relatedTarget: prev ?? stage });
        }
      }
    }
  }

  /** Presses whatever is under the cursor, or `fallback` when hit-testing finds nothing. */
  private down(stage: HTMLElement, fallback?: Element) {
    const target = this.hovered ?? fallback;
    if (!target) return;
    // The synthetic pointer isn't one the browser knows, so capturing it would
    // throw. Capture is a no-op for the ghost; it never leaves mid-press.
    for (const element of [target, ...stage.querySelectorAll("*")]) {
      Object.assign(element, {
        setPointerCapture: () => {},
        releasePointerCapture: () => {},
        hasPointerCapture: () => false,
      });
      this.patched.push(element);
    }
    this.pressed = target;
    this.cursor.dataset.pressed = "";
    this.send(target, "pointerdown", { buttons: 1 });
  }

  private up(stage: HTMLElement, click: boolean) {
    const pressed = this.pressed;
    if (!pressed) return;
    this.pressed = null;
    delete this.cursor.dataset.pressed;
    // Captured, so the release goes where the press went.
    const target = pressed.isConnected ? pressed : (this.hovered ?? stage);
    this.send(target, "pointerup", { buttons: 0 });
    if (click && pressed.isConnected && (target === pressed || pressed.contains(target) || target.contains(pressed))) {
      target.dispatchEvent(
        new MouseEvent("click", { ...this.init(), detail: 1 }),
      );
    }
    for (const element of this.patched) {
      const own = element as unknown as Record<string, unknown>;
      delete own.setPointerCapture;
      delete own.releasePointerCapture;
      delete own.hasPointerCapture;
    }
    this.patched = [];
  }

  private init() {
    const { x, y } = this.point ?? { x: 0, y: 0 };
    return {
      bubbles: true,
      cancelable: true,
      composed: true,
      view: window,
      clientX: x,
      clientY: y,
      screenX: x + window.screenX,
      screenY: y + window.screenY,
      button: 0,
    };
  }

  /** Sends a pointer event and its legacy mouse twin. */
  private send(
    target: Element,
    type: string,
    extra: { buttons?: number; relatedTarget?: Element | null } = {},
  ) {
    const bubbles = type !== "pointerenter" && type !== "pointerleave";
    const init = { ...this.init(), ...extra, bubbles };
    target.dispatchEvent(
      new PointerEvent(type, {
        ...init,
        pointerId: POINTER_ID,
        pointerType: "mouse",
        isPrimary: true,
        width: 1,
        height: 1,
        pressure: extra.buttons ? 0.5 : 0,
      }),
    );
    target.dispatchEvent(new MouseEvent(type.replace("pointer", "mouse"), init));
  }
}
