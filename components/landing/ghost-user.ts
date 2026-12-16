/**
 * A pretend visitor for the landing carousel: a cursor that glides to the main
 * card's button and uses it, by dispatching the same pointer and mouse events
 * a real mouse would. The buttons can't tell the difference, so hover glows,
 * presses, holds and pupil tracking all play for real.
 *
 * Every event it sends has `isTrusted: false`, which is how the carousel tells
 * it apart from the real user. CSS `:hover` never matches a synthetic pointer,
 * so only effects driven by JS events show.
 */

export type GhostDemo =
  | { kind: "tap" }
  | { kind: "hold"; ms: number }
  /** Hover and wander over the button without pressing it. */
  | { kind: "hover"; ms: number };

/**
 * How the ghost uses each button. Anything not listed gets a tap. Buttons whose
 * click would misfire without a real gesture (clipboard writes) or set off the
 * page (detonation, peeling the seal) are only hovered.
 */
const demos: Record<string, GhostDemo> = {
  "hold-button": { kind: "hold", ms: 1800 },
  "demonic-button": { kind: "hold", ms: 2500 },
  "reveal-button": { kind: "hold", ms: 1400 },
  "thruster-button": { kind: "hold", ms: 1200 },
  "copy-button": { kind: "hover", ms: 1200 },
  "slide-to-detonate": { kind: "hover", ms: 1200 },
  "tamper-seal-button": { kind: "hover", ms: 1200 },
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
  'button, [role="button"], [role="switch"], [role="slider"], a, input';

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
      const target = stage.querySelector(TARGET) ?? stage.firstElementChild;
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
      } else {
        await sleep(320, signal);
        this.down(stage);
        await sleep(demo.kind === "hold" ? demo.ms : 130, signal);
        this.up(stage, true);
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
    const from = this.point ?? to();
    const start = performance.now();
    for (;;) {
      const t = Math.min((performance.now() - start) / duration, 1);
      const k = easeInOut(t);
      const end = to();
      // A slight arc instead of a ruler-straight line.
      const bow = Math.sin(Math.PI * t) * 0.12;
      const dx = end.x - from.x;
      const dy = end.y - from.y;
      this.point = {
        x: from.x + dx * k - dy * bow,
        y: from.y + dy * k + dx * bow,
      };
      this.place(stage);
      if (t === 1) return;
      await nextFrame(signal);
    }
  }

  /** Draws the cursor at `point` and sends the move to whatever is under it. */
  private place(stage: HTMLElement) {
    if (!this.point) return;
    const { x, y } = this.point;
    const box = this.region.getBoundingClientRect();
    this.cursor.style.transform = `translate(${x - box.left}px, ${y - box.top}px)`;

    const hit = document.elementFromPoint(x, y);
    this.hover(hit && stage.contains(hit) && hit !== stage ? hit : null, stage);
    if (this.hovered) {
      this.send(this.hovered, "pointermove", { buttons: this.pressed ? 1 : 0 });
    } else if (this.pressed) {
      this.send(stage, "pointermove", { buttons: 1 });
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

  private down(stage: HTMLElement) {
    const target = this.hovered;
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
    const target = this.hovered ?? stage;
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
