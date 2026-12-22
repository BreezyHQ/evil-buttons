"use client";

import * as React from "react";
import { useReducedMotion } from "motion/react";
import { Button } from "@ui-sdk/react/button";
import { cn } from "@/lib/utils";

export interface FlipDotButtonProps
  extends Omit<React.ButtonHTMLAttributes<HTMLButtonElement>, "children"> {
  /** Text on the board. Letters, digits and `! ? . , ' - + :` work, plus `\u2620` for a skull. */
  label?: string;
  /** Text shown for a moment after a click. */
  pressedLabel?: string;
  /** Size of one disc and its gap, in pixels. */
  dotSize?: number;
  /** Milliseconds `pressedLabel` stays up. */
  holdFor?: number;
}

const ROWS = 9;
/** Each letter is 5 columns of 7 discs. The lowest bit is the top disc. */
const FONT: Record<string, string> = {
  A: "7e1111117e", B: "7f49494936", C: "3e41414122", D: "7f4141221c", E: "7f49494941",
  F: "7f09090901", G: "3e4149497a", H: "7f0808087f", I: "417f41", J: "2040413f01",
  K: "7f08142241", L: "7f40404040", M: "7f020c027f", N: "7f0408107f", O: "3e4141413e",
  P: "7f09090906", Q: "3e4151215e", R: "7f09192946", S: "4649494931", T: "01017f0101",
  U: "3f4040403f", V: "1f2040201f", W: "3f4038403f", X: "6314081463", Y: "0708700807",
  Z: "6151494543", 0: "3e5149453e", 1: "427f40", 2: "4261514946", 3: "2141454b31",
  4: "1814127f10", 5: "2745454539", 6: "3c4a494930", 7: "0171090503", 8: "3649494936",
  9: "064949291e", " ": "000000", "!": "5f", "?": "0201510906", ".": "40", ",": "5030",
  "'": "07", "-": "080808", "+": "08083e0808", ":": "24", "\u2620": "1e33731f73331e",
};

const columnsOf = (text: string) =>
  Array.from(text.toUpperCase()).flatMap((char, i) => {
    const code = FONT[char] ?? FONT["?"];
    const columns = code.match(/../g)!.map((pair) => parseInt(pair, 16));
    return i ? [0, ...columns] : columns;
  });

const FLIP_MS = 150;
/** How long a disc stays turned after the cursor has brushed it. */
const BRUSH_MS = 280;
/** Time for the wave to cross one disc, and how wide its crest is. */
const WAVE_MS = 13;
const CREST_MS = 120;

export const FlipDotButton = React.forwardRef<HTMLButtonElement, FlipDotButtonProps>(
  (
    {
      label = "Don't",
      pressedLabel = "\u2620boo\u2620",
      dotSize = 4,
      holdFor = 1500,
      onClick,
      className,
      disabled,
      type = "button",
      ...props
    },
    ref,
  ) => {
    const reduceMotion = useReducedMotion() ?? false;
    const canvasRef = React.useRef<HTMLCanvasElement>(null);
    const pressRef = React.useRef<((x: number, y: number) => void) | null>(null);
    const columns = Math.max(columnsOf(label).length, columnsOf(pressedLabel).length) + 4;

    React.useEffect(() => {
      const canvas = canvasRef.current;
      const context = canvas?.getContext("2d");
      const button = canvas?.closest("button");
      if (!canvas || !context || !button) return;

      const total = columns * ROWS;
      const bitmap = (text: string) => {
        const source = columnsOf(text);
        const left = Math.floor((columns - source.length) / 2);
        const bits = new Uint8Array(total);
        source.forEach((column, x) => {
          for (let y = 0; y < 7; y++) bits[(y + 1) * columns + left + x] = (column >> y) & 1;
        });
        return bits;
      };
      const resting = bitmap(label);
      const pressed = bitmap(pressedLabel);
      let from = resting;
      let to = resting;
      const turnAt = new Float64Array(total);
      const brushedUntil = new Float64Array(total);
      // 0 shows the dark side of a disc and 1 the bright one. Between them it is edge on.
      const angle = Float32Array.from(resting);
      let frame = 0;
      let last = 0;
      let timer = 0;

      const ratio = Math.min(3, window.devicePixelRatio || 1);
      canvas.width = columns * dotSize * ratio;
      canvas.height = ROWS * dotSize * ratio;
      context.scale(ratio, ratio);

      const paint = () => {
        const style = getComputedStyle(canvas);
        const off = style.getPropertyValue("--disc-off");
        const on = style.getPropertyValue("--disc-on");
        context.clearRect(0, 0, columns * dotSize, ROWS * dotSize);
        const radius = dotSize * 0.43;
        for (const side of [0, 1]) {
          context.fillStyle = side ? on : off;
          context.beginPath();
          for (let i = 0; i < total; i++) {
            if ((angle[i] >= 0.5 ? 1 : 0) !== side) continue;
            const x = ((i % columns) + 0.5) * dotSize;
            const y = (Math.floor(i / columns) + 0.5) * dotSize;
            const open = Math.max(0.12, Math.abs(Math.cos(angle[i] * Math.PI)));
            context.moveTo(x + radius, y);
            context.ellipse(x, y, radius, radius * open, 0, 0, Math.PI * 2);
          }
          context.fill();
        }
      };

      const tick = (now: number) => {
        const step = reduceMotion ? 1 : Math.min(1, (now - last) / FLIP_MS);
        last = now;
        let busy = false;
        for (let i = 0; i < total; i++) {
          let want = now >= turnAt[i] ? to[i] : from[i];
          if (now < turnAt[i]) {
            busy = true;
            if (!reduceMotion && now > turnAt[i] - CREST_MS) want = 1;
          }
          if (now < brushedUntil[i]) {
            busy = true;
            want = want ? 0 : 1;
          }
          if (angle[i] !== want) {
            busy = true;
            angle[i] = angle[i] < want ? Math.min(want, angle[i] + step) : Math.max(want, angle[i] - step);
          }
        }
        paint();
        frame = busy ? requestAnimationFrame(tick) : 0;
      };
      const wake = () => {
        if (frame) return;
        last = performance.now();
        frame = requestAnimationFrame(tick);
      };

      const spot = (x: number, y: number) => {
        const box = canvas.getBoundingClientRect();
        return {
          column: ((x - box.left) / box.width) * columns - 0.5,
          row: ((y - box.top) / box.height) * ROWS - 0.5,
        };
      };
      const turn = (next: Uint8Array<ArrayBuffer>, column: number, row: number) => {
        const now = performance.now();
        from = to;
        to = next;
        for (let i = 0; i < total; i++) {
          const distance = Math.hypot((i % columns) - column, Math.floor(i / columns) - row);
          turnAt[i] = reduceMotion ? now : now + CREST_MS + distance * WAVE_MS;
          brushedUntil[i] = 0;
        }
        wake();
      };

      pressRef.current = (x, y) => {
        const { column, row } = spot(x, y);
        window.clearTimeout(timer);
        turn(pressed, column, row);
        timer = window.setTimeout(() => turn(resting, column, row), holdFor + columns * WAVE_MS);
      };

      const brush = (event: PointerEvent) => {
        if (reduceMotion || event.pointerType === "touch" || button.disabled) return;
        const { column, row } = spot(event.clientX, event.clientY);
        const until = performance.now() + BRUSH_MS;
        for (let i = 0; i < total; i++) {
          if (Math.hypot((i % columns) - column, Math.floor(i / columns) - row) < 1.7) {
            brushedUntil[i] = until;
          }
        }
        wake();
      };
      button.addEventListener("pointermove", brush);

      paint();
      // The colors come from CSS, so a theme change only needs a repaint.
      const theme = new MutationObserver(paint);
      theme.observe(document.documentElement, { attributeFilter: ["class", "data-theme"] });
      return () => {
        cancelAnimationFrame(frame);
        window.clearTimeout(timer);
        button.removeEventListener("pointermove", brush);
        theme.disconnect();
        pressRef.current = null;
      };
    }, [columns, dotSize, holdFor, label, pressedLabel, reduceMotion]);

    const handleClick = (event: React.MouseEvent<HTMLElement>) => {
      onClick?.(event as React.MouseEvent<HTMLButtonElement>);
      if (disabled || event.defaultPrevented) return;
      const box = event.currentTarget.getBoundingClientRect();
      // Keyboard clicks have no position, so the wave starts in the middle.
      if (event.detail) pressRef.current?.(event.clientX, event.clientY);
      else pressRef.current?.(box.left + box.width / 2, box.top + box.height / 2);
    };

    return (
      <Button
        ref={ref}
        type={type}
        disabled={disabled}
        aria-label={label}
        onClick={handleClick}
        className={cn(
          "inline-flex cursor-pointer items-center justify-center rounded-[6px] bg-[#111112] p-1 outline-none select-none dark:bg-[#f3f2ec]",
          "transition-[scale] duration-300 ease-[cubic-bezier(0.34,1.35,0.64,1)] active:scale-[0.98] active:duration-100 motion-reduce:active:scale-100",
          "focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-background disabled:cursor-not-allowed disabled:opacity-50",
          className,
        )}
        {...props}
      >
        <canvas
          ref={canvasRef}
          aria-hidden
          className="block [--disc-off:#262628] [--disc-on:#ffd60a] dark:[--disc-off:#dedcd2] dark:[--disc-on:#141414]"
          style={{ width: columns * dotSize, height: ROWS * dotSize }}
        />
      </Button>
    );
  },
);

FlipDotButton.displayName = "FlipDotButton";

export default FlipDotButton;
