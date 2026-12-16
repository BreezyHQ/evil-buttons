"use client";

import * as React from "react";
import { Button } from "@ui-sdk/react/button";
import {
  animate,
  motionValue,
  useReducedMotion,
  type AnimationPlaybackControls,
  type ValueAnimationTransition,
} from "motion/react";
import { cn } from "@/lib/utils";

type SealState = "sealed" | "peeling" | "tearing" | "armed" | "fired";

export interface TamperSealButtonProps
  extends Omit<React.ButtonHTMLAttributes<HTMLButtonElement>, "children"> {
  /** The action label, revealed once the seal is broken. */
  children?: React.ReactNode;
  /** Text printed on the seal itself. */
  sealLabel?: string;
  /** Serial number printed on the seal. Every fresh seal counts up by one. */
  serial?: number;
  /** Share of the seal (0-1) that must be lifted on release for it to tear free. */
  tearThreshold?: number;
  /** Milliseconds after a click before a fresh seal is pressed back on. Set to 0 to stay unsealed. */
  resealAfter?: number;
  /** Fired the moment the seal tears free and the button becomes live. */
  onSealBreak?: () => void;
}

type Point = { x: number; y: number };

/** Inset of the seal from the button edge, in px. */
const INSET = 3;
/**
 * The seal's artwork is drawn for a 32px-tall seal and scaled to the real one:
 * shapes by `k`, type by `√k`, so text grows more gently than the shapes do.
 */
const DESIGN_HEIGHT = 32;
/** Where the corner tab rests: a small dog-ear lifted off the top-right corner. */
const REST: Point = { x: -8, y: 7 };
/** How far the tab lifts while the pointer is anywhere over the seal: an invitation. */
const PEEK: Point = { x: -10, y: 8.5 };
/** How far the tab lifts while the tab itself is hovered. */
const HOVER: Point = { x: -13, y: 11 };
/** Brushed-foil noise: long along the seal, fine across it. */
const BRUSH_FREQUENCY = "0.004 0.85";
/** Shared ease-out for everything that settles: hover, glare, wake-up. */
const EASE_OUT = "cubic-bezier(0.22, 1, 0.36, 1)";

/**
 * The padlock's shackle, raised by `rise` (in the icon's 24px units). The long right
 * leg stays seated in the body while the short left leg comes free, as on a real lock.
 */
const shackle = (rise: number) =>
  `M17.573 9.239V${9 - rise}c0-3.314-2.495-6-5.573-6S6.427 ${5.686 - rise} 6.427 ${9 - rise}v.239`;
/** How far the shackle rises when the lock is fully open. */
const SHACKLE_RISE = 3.4;
/** Haptic pattern for the tear, in ms: a firm pulse, a beat, a lighter one. */
const TEAR_BUZZ = [14, 40, 10];

/**
 * The value from the latest render, for timers and listeners that outlive the render
 * that set them up. Works on every React 19 release (useEffectEvent needs 19.2).
 */
function useLatest<T>(value: T) {
  const ref = React.useRef(value);
  React.useLayoutEffect(() => {
    ref.current = value;
  });
  return ref;
}

/*
 * The padlock and dustbin paths below come from the free Pikaicons set
 * (https://pikaicons.com, @pikaicons/core-free), under this licence:
 *
 * MIT License
 *
 * Copyright (c) 2026 Pikaicons
 *
 * Permission is hereby granted, free of charge, to any person obtaining a copy
 * of this software and associated documentation files (the "Software"), to deal
 * in the Software without restriction, including without limitation the rights
 * to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
 * copies of the Software, and to permit persons to whom the Software is
 * furnished to do so, subject to the following conditions:
 *
 * The above copyright notice and this permission notice shall be included in all
 * copies or substantial portions of the Software.
 *
 * THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
 * IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
 * FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
 * AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
 * LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
 * OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
 * SOFTWARE.
 */

/**
 * lock-close (duotone) from Pikaicons, drawn inside the seal's SVG at (x, y) and
 * `size` px. The shackle is drawn on its own so it can open as the seal is peeled.
 */
const SealLock = ({
  x,
  y,
  size,
  color,
  shackleRef,
}: {
  x: number;
  y: number;
  size: number;
  color: string;
  shackleRef: React.Ref<SVGPathElement>;
}) => (
  <g transform={`translate(${x} ${y}) scale(${size / 24})`} color={color}>
    <path
      fill="currentColor"
      opacity=".28"
      d="M4.143 15.498c-.154-2.001-.232-3.002.02-3.795.338-1.059 1.071-1.916 2.022-2.366q.117-.056.242-.098C7.113 9 8.035 9 9.697 9h4.606c1.662 0 2.584 0 3.27.239q.126.043.242.098c.951.45 1.684 1.307 2.021 2.366.253.793.176 1.794.02 3.795-.133 1.723-.2 2.584-.507 3.26-.41.901-1.119 1.604-1.987 1.969-.65.273-1.454.273-3.06.273H9.698c-1.605 0-2.408 0-3.06-.273-.867-.365-1.577-1.068-1.986-1.969-.308-.676-.374-1.537-.508-3.26Z"
    />
    <path
      fill="none"
      stroke="currentColor"
      strokeLinecap="round"
      strokeLinejoin="round"
      strokeWidth="2.2"
      d="M12 17v-2m0 0c.513 0 .929-.448.929-1s-.416-1-.929-1-.929.448-.929 1 .416 1 .929 1ZM17.573 9.239C16.887 9 15.965 9 14.303 9H9.697c-1.662 0-2.584 0-3.27.239m11.146 0q.126.043.242.098c.951.45 1.684 1.307 2.021 2.366.253.793.176 1.794.02 3.795-.133 1.723-.2 2.584-.507 3.26-.41.901-1.119 1.604-1.987 1.969-.65.273-1.454.273-3.06.273H9.698c-1.605 0-2.408 0-3.06-.273-.867-.365-1.577-1.068-1.986-1.969-.308-.676-.374-1.537-.508-3.26-.154-2.001-.232-3.002.02-3.795.338-1.059 1.071-1.916 2.022-2.366q.117-.056.242-.098"
    />
    <path
      ref={shackleRef}
      fill="none"
      stroke="currentColor"
      strokeLinecap="round"
      strokeLinejoin="round"
      strokeWidth="2.2"
      d={shackle(0)}
    />
  </g>
);

/** delete-dustbin-01 (duotone) from Pikaicons. */
const DustbinIcon = ({ className, live }: { className?: string; live: boolean }) => (
  // overflow-visible: the opening lid tilts up past the top of the 24px box.
  <svg aria-hidden viewBox="0 0 24 24" fill="none" className={cn("overflow-visible", className)}>
    <path
      fill="currentColor"
      opacity=".28"
      d="M6 6h12v9c0 1.864 0 2.796-.305 3.53a4 4 0 0 1-2.164 2.165C14.796 21 13.864 21 12 21s-2.796 0-3.53-.305a4 4 0 0 1-2.166-2.164C6 17.796 6 16.864 6 15z"
    />
    <path
      stroke="currentColor"
      strokeLinecap="round"
      strokeLinejoin="round"
      strokeWidth="2"
      d="M6 6h12v9c0 1.864 0 2.796-.305 3.53a4 4 0 0 1-2.164 2.165C14.796 21 13.864 21 12 21s-2.796 0-3.53-.305a4 4 0 0 1-2.166-2.164C6 17.796 6 16.864 6 15z"
    />
    {/* The lid, hinged at its right end: it opens on hover and slams shut on press. */}
    <path
      stroke="currentColor"
      strokeLinecap="round"
      strokeLinejoin="round"
      strokeWidth="2"
      d="m16 6-1.106-2.211a3.236 3.236 0 0 0-5.788 0L8 6M4 6h16"
      className={cn(
        "origin-[100%_100%] transition-[rotate,translate] duration-200 ease-[cubic-bezier(0.34,1.56,0.64,1)] [transform-box:fill-box] motion-reduce:transition-none",
        live &&
          "group-hover/seal:-translate-y-px group-hover/seal:rotate-[14deg] group-focus-visible/seal:-translate-y-px group-focus-visible/seal:rotate-[14deg] group-active/seal:translate-y-0 group-active/seal:rotate-0 group-active/seal:duration-75 group-active/seal:ease-in motion-reduce:rotate-0! motion-reduce:translate-y-0!",
      )}
    />
  </svg>
);

/** Clip a polygon to the half-plane where `side(p) >= 0`, recording where it crosses the edge. */
function clipPolygon(points: Point[], side: (p: Point) => number, crossings?: Point[]) {
  const out: Point[] = [];
  for (let i = 0; i < points.length; i += 1) {
    const a = points[i];
    const b = points[(i + 1) % points.length];
    const sa = side(a);
    const sb = side(b);
    if (sa >= 0) out.push(a);
    if ((sa >= 0) !== (sb >= 0)) {
      const t = sa / (sa - sb);
      const hit = { x: a.x + (b.x - a.x) * t, y: a.y + (b.y - a.y) * t };
      out.push(hit);
      crossings?.push(hit);
    }
  }
  return out;
}

/**
 * The seal's outline as a polygon, with each rounded corner traced in short
 * segments. The flap is drawn as this shape (clipped to the lifted part) rather
 * than as a clipped rectangle, so its box is exactly what it paints.
 */
function roundedRect(w: number, h: number, r: number, steps = 6): Point[] {
  const radius = Math.min(r, w / 2, h / 2);
  const corners = [
    { cx: radius, cy: radius, from: Math.PI },
    { cx: w - radius, cy: radius, from: Math.PI * 1.5 },
    { cx: w - radius, cy: h - radius, from: 0 },
    { cx: radius, cy: h - radius, from: Math.PI * 0.5 },
  ];
  const points: Point[] = [];
  for (const corner of corners) {
    for (let i = 0; i <= steps; i += 1) {
      const angle = corner.from + (i / steps) * (Math.PI / 2);
      points.push({ x: corner.cx + Math.cos(angle) * radius, y: corner.cy + Math.sin(angle) * radius });
    }
  }
  return points;
}

function polygonArea(points: Point[]) {
  let area = 0;
  for (let i = 0; i < points.length; i += 1) {
    const a = points[i];
    const b = points[(i + 1) % points.length];
    area += a.x * b.y - b.x * a.y;
  }
  return Math.abs(area) / 2;
}

const toPoints = (points: Point[]) =>
  points.length ? points.map((p) => `${p.x.toFixed(2)},${p.y.toFixed(2)}`).join(" ") : "0,0";

export const TamperSealButton = React.forwardRef<HTMLButtonElement, TamperSealButtonProps>(
  (
    {
      children = "Delete project",
      sealLabel = "Peel to unlock",
      serial = 4213,
      tearThreshold = 0.4,
      resealAfter = 1600,
      onSealBreak,
      onClick,
      onPointerDown,
      onPointerMove,
      onPointerUp,
      onPointerCancel,
      onPointerEnter,
      onPointerLeave,
      onFocus,
      onBlur,
      onKeyDown,
      className,
      disabled,
      type = "button",
      ...props
    },
    ref,
  ) => {
    const reduceMotion = useReducedMotion();
    const rawId = React.useId();
    const id = rawId.replace(/[^a-zA-Z0-9_-]/g, "");

    const [state, setState] = React.useState<SealState>("sealed");
    const [size, setSize] = React.useState<{ w: number; h: number } | null>(null);
    const k = size ? size.h / DESIGN_HEIGHT : 1;
    const tk = Math.sqrt(k);
    /** A corner pose, scaled to this seal. */
    const pose = (p: Point): Point => ({ x: p.x * k, y: p.y * k });
    const [serialNo, setSerialNo] = React.useState(serial);

    const buttonRef = React.useRef<HTMLButtonElement | null>(null);
    const overlayRef = React.useRef<SVGSVGElement | null>(null);
    const stuckClipRef = React.useRef<SVGPolygonElement | null>(null);
    const liftShapeRef = React.useRef<SVGPolygonElement | null>(null);
    const shackleRef = React.useRef<SVGPathElement | null>(null);
    const flapRef = React.useRef<SVGGElement | null>(null);
    const shadowRef = React.useRef<SVGGElement | null>(null);
    const creaseRef = React.useRef<SVGLineElement | null>(null);
    const creaseGlowRef = React.useRef<SVGLineElement | null>(null);
    const shadowBlurRef = React.useRef<SVGFEGaussianBlurElement | null>(null);
    const foldRollRef = React.useRef<SVGLinearGradientElement | null>(null);
    const backGradRef = React.useRef<SVGLinearGradientElement | null>(null);
    const holoRef = React.useRef<SVGLinearGradientElement | null>(null);
    const sealGlareRef = React.useRef<SVGGElement | null>(null);
    const landShadowRef = React.useRef<HTMLSpanElement | null>(null);
    const glintRef = React.useRef<SVGGElement | null>(null);
    const liveGlareRef = React.useRef<HTMLSpanElement | null>(null);
    const iconRef = React.useRef<HTMLSpanElement | null>(null);
    const overButtonRef = React.useRef(false);
    const overTabRef = React.useRef(false);
    /** Keyboard focus (focus-visible only) lifts the corner like a hover. */
    const focusedRef = React.useRef(false);
    /** Swallows the click that follows a peel cancelled with Escape. */
    const swallowClickRef = React.useRef(false);
    /** The window listener for Escape while a peel is in progress. */
    const escapeRef = React.useRef<((event: KeyboardEvent) => void) | null>(null);

    const stateRef = React.useRef<SealState>("sealed");
    const qRef = React.useRef<Point>({ x: 0, y: 0 });
    const liftedRef = React.useRef(0);
    const dragRef = React.useRef<{ start: Point; from: Point; pointerId: number; pointerType: string } | null>(
      null,
    );
    /**
     * How hard the adhesive is holding at the peel line, 0-1: `target` is set by the
     * pull, `shown` eases up towards it and drops at once when the glue lets go.
     */
    const glueRef = React.useRef({ target: 0, shown: 0 });
    /** How fast the corner is moving, smoothed, 0 (still) to 1 (a fast pull); see draw. */
    const speedRef = React.useRef({ at: 0, q: { x: 0, y: 0 }, value: 0 });
    const glueLineRef = React.useRef<SVGLineElement | null>(null);
    /** Time of the last drag release; the click that follows it is not an activation. */
    const dragEndedAtRef = React.useRef(-Infinity);
    /**
     * The pointer still held down after its pull tore the seal off on its own. Its
     * release belongs to the peel, so the click that follows must not fire the action.
     */
    const tornPointerRef = React.useRef<number | null>(null);
    /**
     * False while the button is out of the page: unmounted, or hidden by a Suspense
     * boundary. A tear that finishes then is held in `pendingFinishRef` instead.
     */
    const mountedRef = React.useRef(false);
    /** A tear that finished while hidden, completed when the button shows again. */
    const pendingFinishRef = React.useRef<(() => void) | null>(null);
    /** The tear in progress: completes it, wherever it has got to. */
    const tearFinishRef = React.useRef<(() => void) | null>(null);
    /** The consumer's callback as of the latest render, not the one the tear began in. */
    const onSealBreakRef = useLatest(onSealBreak);
    /** When the fresh seal goes back on, fixed at the click that fired the action. */
    const resealAtRef = React.useRef(0);
    const animRef = React.useRef<AnimationPlaybackControls | null>(null);
    const holoAnimRef = React.useRef<AnimationPlaybackControls | null>(null);
    const flickTimerRef = React.useRef<number | null>(null);
    /** The beat between the rip and the button waking up, while the seal is in the air. */
    const wakeTimerRef = React.useRef<number | null>(null);
    const labelRef = React.useRef<HTMLSpanElement | null>(null);
    const serialRef = React.useRef<SVGTextElement | null>(null);
    /** The peeling corner's spring state (see stepFollow). */
    const followRef = React.useRef({
      raf: null as number | null,
      pos: { x: 0, y: 0 },
      vel: { x: 0, y: 0 },
      target: { x: 0, y: 0 },
      /** How far the adhesive has let go so far (distance of the corner from rest). */
      held: 0,
      last: 0,
      lastShudder: 0,
      /** How much more pull the glue holds before it next lets go; uneven, like real adhesive. */
      grip: 1,
    });

    const setButtonRef = (node: HTMLButtonElement | null) => {
      buttonRef.current = node;
      if (typeof ref === "function") {
        // React 19 callback refs may return their own cleanup; pass it on.
        const cleanup: unknown = ref(node);
        return () => {
          buttonRef.current = null;
          if (typeof cleanup === "function") cleanup();
          else ref(null);
        };
      }
      if (ref) ref.current = node;
      return () => {
        buttonRef.current = null;
        if (ref) ref.current = null;
      };
    };

    const go = (next: SealState) => {
      stateRef.current = next;
      setState(next);
    };

    // Measure the seal area; the geometry below works in its own pixel space.
    React.useLayoutEffect(() => {
      const node = buttonRef.current;
      if (!node) return;
      const measure = () => {
        const w = Math.max(node.offsetWidth - INSET * 2, 1);
        const h = Math.max(node.offsetHeight - INSET * 2, 1);
        setSize((prev) => (prev && prev.w === w && prev.h === h ? prev : { w, h }));
      };
      measure();
      if (typeof ResizeObserver === "undefined") return;
      const observer = new ResizeObserver(measure);
      observer.observe(node);
      return () => observer.disconnect();
    }, []);

    // A layout effect, so the flag drops before React takes the button out of the DOM.
    // Suspense reruns it when it shows hidden content again: a tear that finished in
    // the meantime completes then, rather than leaving the button stuck mid-tear.
    React.useLayoutEffect(() => {
      mountedRef.current = true;
      const pending = pendingFinishRef.current;
      pendingFinishRef.current = null;
      pending?.();
      return () => {
        mountedRef.current = false;
      };
    }, []);

    React.useEffect(() => {
      const follow = followRef.current;
      return () => {
        animRef.current?.stop();
        holoAnimRef.current?.stop();
        if (flickTimerRef.current !== null) window.clearTimeout(flickTimerRef.current);
        if (wakeTimerRef.current !== null) window.clearTimeout(wakeTimerRef.current);
        // Hidden mid-tear (by Activity, say) cancels the timers and animations above, so
        // the tear could never finish: keep it, to complete when the button shows again.
        if (tearFinishRef.current) pendingFinishRef.current = tearFinishRef.current;
        if (follow.raf !== null) cancelAnimationFrame(follow.raf);
        if (escapeRef.current) window.removeEventListener("keydown", escapeRef.current);
      };
    }, []);

    /**
     * Draw the seal with its top-right corner pulled to `offset` (relative to
     * that corner). The fold is the perpendicular bisector between the corner
     * and where it was pulled; everything on the corner's side of the fold is
     * lifted and mirrored across it.
     */
    const draw = React.useCallback(
      (offset: Point) => {
        if (!size) return;
        const { w, h } = size;
        const corner = { x: w, y: 0 };
        // The corner can only be pulled inwards (left and down).
        const q = { x: corner.x + Math.min(offset.x, 0), y: corner.y + Math.max(offset.y, 0) };
        qRef.current = { x: q.x - corner.x, y: q.y - corner.y };

        // How fast the corner is travelling, eased so one jumpy frame doesn't flicker the
        // fold. Samples closer than a few ms apart (two draws in one frame) are skipped.
        const scale = h / DESIGN_HEIGHT;
        const now = performance.now();
        const speed = speedRef.current;
        const elapsed = (now - speed.at) / 1000;
        if (elapsed > 0.004) {
          const moved = Math.hypot(qRef.current.x - speed.q.x, qRef.current.y - speed.q.y);
          const raw = Math.min(1, moved / elapsed / (500 * scale));
          speed.value = elapsed > 0.1 ? raw * 0.5 : speed.value + (raw - speed.value) * Math.min(1, elapsed * 14);
          speed.at = now;
          speed.q = qRef.current;
        }
        const fast = speed.value;

        const rect: Point[] = [
          { x: 0, y: 0 },
          { x: w, y: 0 },
          { x: w, y: h },
          { x: 0, y: h },
        ];
        const nx = q.x - corner.x;
        const ny = q.y - corner.y;
        const len = Math.hypot(nx, ny);

        if (len < 0.5) {
          stuckClipRef.current?.setAttribute("points", toPoints(rect));
          liftShapeRef.current?.setAttribute("points", "0,0");
          flapRef.current?.setAttribute("visibility", "hidden");
          shadowRef.current?.setAttribute("visibility", "hidden");
          creaseRef.current?.setAttribute("visibility", "hidden");
          creaseGlowRef.current?.setAttribute("visibility", "hidden");
          glueLineRef.current?.setAttribute("visibility", "hidden");
          liftedRef.current = 0;
          shackleRef.current?.setAttribute("d", shackle(0));
          return;
        }

        const u = { x: nx / len, y: ny / len };
        const mid = { x: (corner.x + q.x) / 2, y: (corner.y + q.y) / 2 };
        const side = (p: Point) => (p.x - mid.x) * u.x + (p.y - mid.y) * u.y;

        const crossings: Point[] = [];
        const stuck = clipPolygon(rect, side, crossings);
        const lifted = clipPolygon(rect, (p) => -side(p));
        liftedRef.current = polygonArea(lifted) / (w * h);
        // The padlock unlocks as the seal comes away: the shackle stays seated through
        // the hover lift, starts to rise with a real pull, and is fully open just before
        // the tear point. Eased at both ends, so it eases off the latch and settles open.
        const open = Math.min(1, Math.max(0, (liftedRef.current - 0.02) / (tearThreshold * 0.9 - 0.02)));
        shackleRef.current?.setAttribute("d", shackle(SHACKLE_RISE * open * open * (3 - 2 * open)));
        // The flap itself: the lifted part of the seal's rounded outline.
        const liftedShape = clipPolygon(roundedRect(w, h, h / 4), (p) => -side(p));

        // Reflection across the fold line as an SVG matrix.
        const dist = mid.x * u.x + mid.y * u.y;
        const a = 1 - 2 * u.x * u.x;
        const b = -2 * u.x * u.y;
        const d = 1 - 2 * u.y * u.y;
        const e = 2 * dist * u.x;
        const f = 2 * dist * u.y;
        const matrix = `matrix(${a} ${b} ${b} ${d} ${e} ${f})`;

        stuckClipRef.current?.setAttribute("points", toPoints(stuck));
        liftShapeRef.current?.setAttribute("points", toPoints(liftedShape));
        flapRef.current?.setAttribute("transform", matrix);
        flapRef.current?.setAttribute("visibility", "visible");
        // Lift: the further the flap is pulled, the higher it stands off the seal, so its
        // shadow falls further away, spreads, softens and fades. Light comes from above.
        const height = Math.min(1, len / (h * 2.4));
        const drop = 1.6 + 3.4 * height;
        const spread = 1 + 0.05 * height;
        const pivot = { x: mid.x + u.x * 2, y: mid.y + u.y * 2 };
        shadowRef.current?.setAttribute(
          "transform",
          `translate(${(u.x * drop).toFixed(2)} ${(1.4 * scale + 3.2 * height + u.y * drop).toFixed(2)}) ` +
            `translate(${pivot.x.toFixed(2)} ${pivot.y.toFixed(2)}) scale(${spread.toFixed(3)}) ` +
            `translate(${(-pivot.x).toFixed(2)} ${(-pivot.y).toFixed(2)}) ${matrix}`,
        );
        shadowRef.current?.setAttribute("opacity", (0.34 - 0.12 * height).toFixed(3));
        shadowBlurRef.current?.setAttribute("stdDeviation", (1.2 + 2.4 * height).toFixed(2));
        shadowRef.current?.setAttribute("visibility", "visible");

        // The fold is rounded, not a knife crease: the paper rolls over through a narrow
        // band, shaded where it turns away from the light, then catching it. A slow pull
        // lets the paper roll over wide and soft; a quick yank creases it tight.
        const roll = foldRollRef.current;
        if (roll) {
          const width = Math.min(3.4 * scale * (1.35 - 0.8 * fast), len * 0.3);
          roll.setAttribute("x1", mid.x.toFixed(2));
          roll.setAttribute("y1", mid.y.toFixed(2));
          roll.setAttribute("x2", (mid.x - u.x * width).toFixed(2));
          roll.setAttribute("y2", (mid.y - u.y * width).toFixed(2));
        }

        const grad = backGradRef.current;
        if (grad) {
          grad.setAttribute("x1", mid.x.toFixed(2));
          grad.setAttribute("y1", mid.y.toFixed(2));
          grad.setAttribute("x2", corner.x.toFixed(2));
          grad.setAttribute("y2", corner.y.toFixed(2));
        }

        // The crease: a crisp highlight right on the fold, and a softer band of light
        // just inside it, where the curl of the paper turns towards the light. A quick
        // pull draws the band in tight against a brighter crease; a slow one spreads it.
        // The glue: while the adhesive holds the peel line, fine strands of it stretch
        // between the seal and the flap, growing with the strain and snapping when it gives.
        const glue = glueRef.current.shown;
        const strand = (0.5 + 2.1 * glue) * scale;
        creaseRef.current?.setAttribute("stroke-opacity", (0.8 + 0.2 * fast).toFixed(3));
        creaseRef.current?.setAttribute("stroke-width", ((0.6 + 0.25 * fast) * scale).toFixed(3));
        creaseGlowRef.current?.setAttribute("stroke-opacity", (0.55 + 0.35 * fast).toFixed(3));
        glueLineRef.current?.setAttribute("stroke-width", strand.toFixed(2));
        glueLineRef.current?.setAttribute("stroke-opacity", (0.1 + 0.4 * glue).toFixed(3));
        const creaseLines: [SVGLineElement | null, number][] = [
          [creaseRef.current, 0],
          [creaseGlowRef.current, (1.6 - 0.8 * fast) * scale],
          [glue > 0.02 ? glueLineRef.current : null, strand / 2],
        ];
        if (glue <= 0.02) glueLineRef.current?.setAttribute("visibility", "hidden");
        for (const [line, inset] of creaseLines) {
          if (!line) continue;
          if (crossings.length >= 2) {
            line.setAttribute("x1", (crossings[0].x + u.x * inset).toFixed(2));
            line.setAttribute("y1", (crossings[0].y + u.y * inset).toFixed(2));
            line.setAttribute("x2", (crossings[1].x + u.x * inset).toFixed(2));
            line.setAttribute("y2", (crossings[1].y + u.y * inset).toFixed(2));
            line.setAttribute("visibility", "visible");
          } else {
            line.setAttribute("visibility", "hidden");
          }
        }
      },
      [size, tearThreshold],
    );

    // Lay the seal down at rest when it is first measured or resized. A fresh seal
    // is laid down by reseal() itself, so that its landing can animate the corner.
    React.useLayoutEffect(() => {
      if (stateRef.current !== "sealed" || !size) return;
      const scale = size.h / DESIGN_HEIGHT;
      draw({ x: REST.x * scale, y: REST.y * scale });
    }, [draw, size]);

    /**
     * Move the corner to `target`, as distance and angle around the seal's corner rather
     * than as x and y. A springy tween may overshoot the distance (the paper slaps down
     * past rest and flutters back up), but the angle only ever eases straight to its
     * target: overshooting it in x and y would swing the corner past the seal's edge and
     * fold its whole top edge over for a frame.
     */
    const tweenTo = (target: Point, options: ValueAnimationTransition<number> = {}) => {
      animRef.current?.stop();
      const from = { ...qRef.current };
      const fromLen = Math.hypot(from.x, from.y);
      const toLen = Math.hypot(target.x, target.y);
      const toAngle = Math.atan2(target.y, target.x);
      // A flat corner has no direction of its own: it lifts along the target's.
      const fromAngle = fromLen > 0.5 ? Math.atan2(from.y, from.x) : toAngle;
      let turn = toAngle - fromAngle;
      if (turn > Math.PI) turn -= Math.PI * 2;
      if (turn < -Math.PI) turn += Math.PI * 2;
      // Once the corner has reached its target, every bounce after that is a flutter
      // sized by where it rests, not by how far it travelled: a long pull slaps down and
      // flutters, rather than slapping down and lifting most of the way back up. Pressing
      // flatter than rest is held to a sliver: any further and the fold tucks inside the
      // rounded corner, so the flap would blink out and back.
      const lift = Math.max(toLen * 0.35, 1.5);
      const press = Math.max(toLen * 0.15, 0.75);
      let arrived = false;
      animRef.current = animate<number>(0, 1, {
        ...options,
        onUpdate: (t: number) => {
          if (t >= 1) arrived = true;
          const travel = Math.max(-toLen * 0.5, Math.min(toLen * 0.5, toLen - fromLen));
          const swing = travel * (t - 1);
          const limit = swing < 0 ? press : lift;
          const length = Math.max(
            0,
            arrived ? toLen + limit * Math.tanh(swing / limit) : fromLen + (toLen - fromLen) * t,
          );
          const angle = fromAngle + turn * Math.min(1, Math.max(0, t));
          draw({ x: Math.cos(angle) * length, y: Math.sin(angle) * length });
        },
      });
      return animRef.current;
    };

    /**
     * Settle the corner on a spring. `bouncy` is for paper that has just been let
     * go: it overshoots and flutters before it lies still (follow-through).
     */
    const springTo = (target: Point, bouncy = false) =>
      tweenTo(
        target,
        reduceMotion
          ? { duration: 0 }
          : bouncy
            ? { type: "spring", stiffness: 640, damping: 12 }
            : { type: "spring", stiffness: 520, damping: 17 },
      );

    /** A one-off keyframe animation, skipped entirely under reduced motion. */
    const play = (
      element: Element | null | undefined,
      keyframes: Keyframe[],
      options: KeyframeAnimationOptions,
    ) => (reduceMotion || !element ? null : element.animate(keyframes, options));

    /**
     * Squash and stretch for the whole button, as a volume-preserving wobble:
     * `amount` squashes it flat (wider, shorter), then it rebounds tall and settles.
     */
    const squash = (amount: number, delay = 0, duration = 380) =>
      play(
        buttonRef.current,
        [
          { transform: "scale(1, 1)", easing: "cubic-bezier(0.3, 0, 0.3, 1)" },
          { transform: `scale(${1 + amount * 0.45}, ${1 - amount})`, offset: 0.3, easing: "cubic-bezier(0.3, 0, 0.3, 1)" },
          { transform: `scale(${1 - amount * 0.15}, ${1 + amount * 0.35})`, offset: 0.62, easing: "ease-in-out" },
          { transform: "scale(1, 1)" },
        ],
        { duration, delay },
      );

    /**
     * Tension: while the seal is pulled, the adhesive drags the button towards
     * the hand. It leans (rotate) and shifts (translate), and recoils on release.
     */
    const tensionRef = React.useRef({ rotate: 0, x: 0, y: 0 });
    const tensionAnimRef = React.useRef<Animation | null>(null);

    const setTension = (rotate: number, x: number, y: number) => {
      const button = buttonRef.current;
      if (!button || reduceMotion) return;
      tensionRef.current = { rotate, x, y };
      button.style.rotate = `${rotate.toFixed(2)}deg`;
      button.style.translate = `${x.toFixed(2)}px ${y.toFixed(2)}px`;
    };

    /** Let the tension go: the button swings past centre and back (follow-through). */
    const releaseTension = (strength = 1) => {
      const button = buttonRef.current;
      const { rotate, x, y } = tensionRef.current;
      tensionAnimRef.current?.cancel();
      tensionAnimRef.current = null;
      tensionRef.current = { rotate: 0, x: 0, y: 0 };
      if (!button) return;
      button.style.rotate = "";
      button.style.translate = "";
      if (Math.abs(rotate) < 0.02 && Math.abs(x) < 0.05 && Math.abs(y) < 0.05) return;
      const at = (f: number) => ({
        rotate: `${(rotate * f).toFixed(2)}deg`,
        translate: `${(x * f).toFixed(2)}px ${(y * f).toFixed(2)}px`,
      });
      play(
        button,
        [
          { ...at(1), easing: "cubic-bezier(0.3, 0, 0.2, 1)" },
          { ...at(-0.5 * strength), offset: 0.32, easing: "ease-in-out" },
          { ...at(0.2 * strength), offset: 0.64, easing: "ease-in-out" },
          { ...at(-0.06 * strength), offset: 0.84, easing: "ease-in-out" },
          at(0),
        ],
        { duration: 560 },
      );
    };

    /** Where the tab settles: lifted further over the tab, a little over the seal, flat otherwise. */
    const restTarget = () =>
      pose(overTabRef.current ? HOVER : overButtonRef.current || focusedRef.current ? PEEK : REST);

    /**
     * The glare: one soft band of light shimmering across the foil, while the
     * hologram turns with it. It plays once per hover, and as a fresh seal is
     * smoothed down.
     */
    const sweepSealGlare = (delay: number, duration = 750, easing = "cubic-bezier(0.45, 0, 0.2, 1)") => {
      const glare = sealGlareRef.current;
      if (!glare || !size || reduceMotion) return;
      // Let a shimmer that is already running finish rather than restart it.
      if (glare.getAnimations().some((animation) => animation.playState === "running")) return;
      const timing = { duration, delay, easing };
      const reach = 28 * k;
      // Out of the layout between shimmers, so it never counts towards the button's size.
      glare.style.display = "";
      glare
        .animate(
          [
            { transform: `translateX(${-reach}px)`, opacity: 0 },
            { opacity: 1, offset: 0.15 },
            { opacity: 1, offset: 0.8 },
            { transform: `translateX(${size.w + reach}px)`, opacity: 0 },
          ],
          timing,
        )
        .finished.then(
          () => {
            glare.style.display = "none";
          },
          () => {},
        );
      // Gradients take no CSS transforms, so the hologram turns through its attribute.
      const holo = holoRef.current;
      const cy = size.h / 2;
      const cx = 16 * k;
      holoAnimRef.current?.stop();
      holoAnimRef.current = animate<number>(-60, 60, {
        duration: timing.duration / 1000,
        delay: delay / 1000,
        ease: [0.45, 0, 0.2, 1],
        onUpdate: (angle: number) => holo?.setAttribute("gradientTransform", `rotate(${angle.toFixed(1)} ${cx} ${cy})`),
        onComplete: () => holo?.removeAttribute("gradientTransform"),
      });
    };

    const stopSealGlare = () => {
      const glare = sealGlareRef.current;
      glare?.getAnimations().forEach((animation) => animation.cancel());
      if (glare) glare.style.display = "none";
      holoAnimRef.current?.stop();
      holoRef.current?.removeAttribute("gradientTransform");
    };

    /** ...and once across the black button the moment it comes alive. */
    const sweepLiveGlare = () => {
      if (reduceMotion) return;
      liveGlareRef.current?.animate(
        [
          { transform: "translateX(-110%) skewX(-18deg)", opacity: 0 },
          { opacity: 1, offset: 0.15 },
          { opacity: 1, offset: 0.75 },
          { transform: "translateX(330%) skewX(-18deg)", opacity: 0 },
        ],
        { duration: 760, delay: 220, easing: "cubic-bezier(0.45, 0, 0.2, 1)" },
      );
    };

    /**
     * The button wakes up, overlapping the seal's flight: the bin pops in with an
     * overshoot and a twist, the label follows a beat later, then light runs across.
     */
    const wakeUp = () => {
      play(
        iconRef.current,
        [
          { transform: "scale(0.55) rotate(-16deg)", easing: "cubic-bezier(0.2, 0.7, 0.3, 1)" },
          { transform: "scale(1.2) rotate(6deg)", offset: 0.5, easing: "ease-in-out" },
          { transform: "scale(0.95) rotate(-2deg)", offset: 0.78, easing: "ease-in-out" },
          { transform: "scale(1) rotate(0deg)" },
        ],
        { duration: 540 },
      );
      play(
        labelRef.current,
        [
          { transform: "translateY(4px) scale(0.94)", easing: "cubic-bezier(0.2, 0.7, 0.3, 1)" },
          { transform: "translateY(-1.5px) scale(1.03)", offset: 0.55, easing: "ease-in-out" },
          { transform: "translateY(0) scale(1)" },
        ],
        { duration: 460, delay: 70 },
      );
      sweepLiveGlare();
    };

    /** Tear the seal free: keep pulling until it is fully lifted, then let it fly. */
    const tearOff = () => {
      if (!size || stateRef.current === "tearing" || stateRef.current === "armed") return;
      go("tearing");
      const overlay = overlayRef.current;

      /** Whether the seal's flight has started; a hide can stop the pull before it. */
      let flown = false;
      const finish = () => {
        // Runs once, however many of the timer, the fade and a reveal call it.
        if (tearFinishRef.current !== finish) return;
        // Out of the page: hold on to it. After a real unmount it is simply dropped,
        // so the consumer hears nothing; the button showing again runs it.
        if (!mountedRef.current) {
          pendingFinishRef.current = finish;
          return;
        }
        tearFinishRef.current = null;
        if (!reduceMotion && !flown) {
          // The pull never got to let go: drop the seal and the lean it left behind.
          overlay?.animate([{ opacity: 1 }, { opacity: 0 }], { duration: 160, fill: "forwards" });
          releaseTension();
        }
        go("armed");
        onSealBreakRef.current?.();
        wakeUp();
      };
      tearFinishRef.current = finish;

      if (reduceMotion) {
        overlay
          ?.animate([{ opacity: 1 }, { opacity: 0 }], { duration: 160, fill: "forwards" })
          .finished.then(finish, finish);
        return;
      }

      const pulled = qRef.current;
      const pulledLen = Math.hypot(pulled.x, pulled.y);
      const dir =
        pulledLen > 4
          ? { x: pulled.x / pulledLen, y: pulled.y / pulledLen }
          : { x: -0.82, y: 0.57 };
      // A final yank, then the rest of the adhesive lets go at once: the seal leaves
      // as a half-folded sheet rather than unfolding into a long hanging strip.
      const { w, h } = size;
      const reach = Math.max(0, -w * dir.x, h * dir.y, -w * dir.x + h * dir.y);
      const pullTo = Math.max(pulledLen * 1.15, reach * 1.05);
      const target = { x: dir.x * pullTo, y: dir.y * pullTo };

      // Anticipation: the last of the adhesive holds on, so tension builds before it rips.
      const button = buttonRef.current;
      const held = tensionRef.current;
      const from =
        Math.abs(held.rotate) > 0.05 ? held : { rotate: 0.9, x: dir.x * 1.2, y: dir.y * 1.2 };
      const peak = { rotate: from.rotate * 1.7, x: from.x * 1.6, y: from.y * 1.6 };
      if (button) {
        button.style.rotate = "";
        button.style.translate = "";
        tensionRef.current = peak;
        tensionAnimRef.current = button.animate(
          [
            { rotate: `${from.rotate}deg`, translate: `${from.x}px ${from.y}px` },
            { rotate: `${peak.rotate}deg`, translate: `${peak.x}px ${peak.y}px` },
          ],
          { duration: 300, easing: "cubic-bezier(0.5, 0, 0.9, 0.5)", fill: "forwards" },
        );
      }

      tweenTo(target, { duration: 0.32, ease: [0.5, 0, 0.8, 0.4] }).finished.then(() => {
        if (tearFinishRef.current !== finish) return;
        flown = true;
        // Rip: the button recoils past centre and wobbles, flattening for a beat.
        releaseTension(1.4);
        squash(0.05, 0, 420);
        // The seal flies off in an arc: up and away first, then gravity takes it,
        // spinning about the point the hand is holding.
        const spin = dir.x < 0 ? -1 : 1;
        const held = qRef.current;
        if (overlay) overlay.style.transformOrigin = `${(w + held.x).toFixed(1)}px ${held.y.toFixed(1)}px`;
        overlay?.animate(
          [
            { transform: "translate(0, 0) rotate(0deg) scale(1)", opacity: 1, easing: "cubic-bezier(0.2, 0.7, 0.4, 1)" },
            {
              transform: `translate(${dir.x * 24}px, -16px) rotate(${spin * 12}deg) scale(1.02)`,
              opacity: 1,
              offset: 0.3,
              easing: "cubic-bezier(0.5, 0, 0.9, 0.6)",
            },
            {
              transform: `translate(${dir.x * 64}px, 56px) rotate(${spin * 40}deg) scale(0.86)`,
              opacity: 0,
            },
          ],
          { duration: 480, fill: "forwards" },
        );
        // Overlapping action: the button comes alive while the seal is still in the air.
        wakeTimerRef.current = window.setTimeout(finish, 160);
      });
    };

    /**
     * Press a fresh seal on, the way a hand applies a real one. It comes down from
     * above (larger, with a soft shadow far below it that tightens as it nears),
     * touches down along its left edge with the right side still lifted, and is
     * smoothed flat towards the right. A band of light follows the thumb, the
     * corner springs up where the adhesive did not catch, and the foil twinkles.
     */
    const reseal = () => {
      setSerialNo((value) => value + 1);
      go("sealed");
      const overlay = overlayRef.current;
      if (!overlay) return;
      overlay.getAnimations().forEach((animation) => animation.cancel());
      stopSealGlare();
      // Laid flat while it comes down; the dog-ear only lifts once it is pressed on.
      draw(pose(reduceMotion ? REST : { x: 0, y: 0 }));
      if (reduceMotion) {
        overlay.animate([{ opacity: 0 }, { opacity: 1 }], { duration: 160 });
        return;
      }

      const DURATION = 760;
      const CONTACT = 0.36; // left edge touches down (~275ms)
      const FLAT = 0.74; // smoothed flat to the right edge (~560ms)
      // One transform list throughout, so every frame interpolates cleanly. Hinged on
      // the left edge: a negative rotateY lifts the right side towards the viewer.
      const pose3d = (x: number, y: number, scale: number, turnY: number, turnX: number) =>
        `perspective(${(600 * k).toFixed(0)}px) translate(${(x * k).toFixed(2)}px, ${(y * k).toFixed(2)}px) scale(${scale}) rotateY(${turnY}deg) rotateX(${turnX}deg)`;
      overlay.style.transformOrigin = "0% 50%";
      overlay.animate(
        [
          // Held above the button: nearer, so bigger, tipped towards the hand.
          // Tilted up towards the light, it catches it: brighter while it is in the air.
          { transform: pose3d(7, -6, 1.14, -30, 9), filter: "brightness(1.12)", opacity: 0, easing: "cubic-bezier(0.3, 0, 0.7, 0.6)" },
          { opacity: 1, offset: 0.16 },
          // Touch down on the left edge (gravity: it speeds up into the contact).
          { transform: pose3d(0, 0, 1, -17, 0), filter: "brightness(1.06)", opacity: 1, offset: CONTACT, easing: "cubic-bezier(0.35, 0, 0.45, 1)" },
          // The thumb smooths it flat towards the right...
          { transform: pose3d(0, 0, 1, 0, 0), filter: "brightness(1)", offset: FLAT, easing: "cubic-bezier(0.3, 0, 0.4, 1)" },
          // ...pressing slightly into the button before the adhesive holds it (follow-through).
          { transform: pose3d(0, 0, 1, 1.1, 0), offset: 0.84, easing: "ease-in-out" },
          { transform: pose3d(0, 0, 1, -0.3, 0), offset: 0.93, easing: "ease-in-out" },
          { transform: pose3d(0, 0, 1, 0, 0), filter: "brightness(1)", opacity: 1 },
        ],
        { duration: DURATION },
      );

      // Its shadow: soft and far off while it is high, tightening and darkening as it
      // comes down, then gone once the seal lies flat (the seal's own contact shadow takes over).
      const shadow = landShadowRef.current;
      if (shadow) {
        shadow.style.display = "";
        shadow
          .animate(
            [
              { transform: `translate(${12 * k}px, ${14 * k}px) scale(1.08)`, filter: "blur(9px)", opacity: 0, easing: "cubic-bezier(0.3, 0, 0.7, 0.6)" },
              { opacity: 0.18, offset: 0.16 },
              { transform: `translate(${3 * k}px, ${3 * k}px) scale(1)`, filter: "blur(3px)", opacity: 0.42, offset: CONTACT, easing: "cubic-bezier(0.35, 0, 0.45, 1)" },
              { transform: "translate(0px, 0.5px) scale(1)", filter: "blur(1px)", opacity: 0.12, offset: FLAT, easing: "ease-out" },
              { transform: "translate(0px, 0px) scale(1)", filter: "blur(1px)", opacity: 0 },
            ],
            { duration: DURATION },
          )
          .finished.then(
            () => {
              shadow.style.display = "none";
            },
            () => {},
          );
      }

      // The button gives a little as the edge lands, more as the thumb presses it flat,
      // then springs back up tall: one continuous motion, so the two beats never fight.
      const pressStart = DURATION * CONTACT - 20;
      const pressAt = (time: number) => (time - pressStart) / 560;
      play(
        buttonRef.current,
        [
          { transform: "scale(1, 1)", easing: "cubic-bezier(0.3, 0, 0.3, 1)" },
          { transform: "scale(1.012, 0.972)", offset: pressAt(pressStart + 70), easing: "ease-in-out" },
          { transform: "scale(1.004, 0.992)", offset: pressAt(DURATION * FLAT - 90), easing: "cubic-bezier(0.4, 0, 0.6, 1)" },
          { transform: "scale(1.02, 0.955)", offset: pressAt(DURATION * FLAT + 10), easing: "cubic-bezier(0.3, 0, 0.3, 1)" },
          { transform: "scale(0.994, 1.016)", offset: pressAt(DURATION * FLAT + 150), easing: "ease-in-out" },
          { transform: "scale(1, 1)" },
        ],
        { duration: 560, delay: pressStart },
      );

      // A band of light runs ahead of the thumb as it smooths the seal down, and the
      // hologram turns as the light crosses it.
      sweepSealGlare(DURATION * CONTACT - 30, DURATION * (FLAT - CONTACT) + 130, "cubic-bezier(0.35, 0, 0.3, 1)");

      // The corner the thumb never quite reached springs up, flutters, and settles.
      flickTimerRef.current = window.setTimeout(() => {
        if (stateRef.current !== "sealed") return;
        tweenTo(pose({ x: -16, y: 14 }), { duration: 0.11, ease: "easeOut" }).finished.then(() => {
          if (stateRef.current === "sealed" && !dragRef.current) springTo(restTarget(), true);
        });
      }, DURATION * FLAT + 20);

      // The serial rolls over to the next number once the seal has settled.
      play(
        serialRef.current,
        [
          { transform: "translateY(5px)", opacity: 0, easing: "cubic-bezier(0.2, 0.7, 0.3, 1)" },
          { transform: "translateY(-1px)", opacity: 1, offset: 0.7, easing: "ease-in-out" },
          { transform: "translateY(0)", opacity: 1 },
        ],
        { duration: 340, delay: DURATION * FLAT + 60, fill: "backwards" },
      );

      // And a final twinkle at the dog-ear: fresh, sealed, ready.
      const glint = glintRef.current;
      if (glint) {
        glint.style.display = "";
        const stars = Array.from(glint.querySelectorAll<SVGElement>("[data-star]"));
        const runs = stars.map((star, index) =>
          star.animate(
            [
              { transform: "scale(0) rotate(-45deg)", opacity: 0, easing: "cubic-bezier(0.2, 0.8, 0.3, 1)" },
              { transform: "scale(1.15) rotate(10deg)", opacity: 1, offset: 0.4, easing: "cubic-bezier(0.5, 0, 0.8, 0.4)" },
              { transform: "scale(0) rotate(45deg)", opacity: 0 },
            ],
            { duration: index === 0 ? 520 : 420, delay: DURATION + 240 + index * 130, fill: "backwards" },
          ),
        );
        Promise.all(runs.map((run) => run.finished)).then(
          () => {
            glint.style.display = "none";
          },
          () => {},
        );
      }
    };

    // The fresh seal goes on from the render it lands in, so it is laid to the button's
    // size at that moment, even if the button was resized while it stood open.
    const resealRef = useLatest(reseal);
    React.useEffect(() => {
      if (state !== "fired") return;
      const timer = window.setTimeout(() => resealRef.current(), Math.max(0, resealAtRef.current - performance.now()));
      return () => window.clearTimeout(timer);
    }, [state, resealRef]);

    const isTab = (target: EventTarget | null) =>
      target instanceof Element && target.closest("[data-seal-tab]") !== null;

    /**
     * The corner has weight: while peeling it chases where the hand wants it on a stiff,
     * slightly underdamped spring, so it trails the pointer and overshoots a touch when
     * the pointer stops.
     */

    const stopFollow = () => {
      if (followRef.current.raf !== null) cancelAnimationFrame(followRef.current.raf);
      followRef.current.raf = null;
    };

    const stepFollow = (now: number) => {
      followRef.current.raf = null;
      if (!dragRef.current || stateRef.current !== "peeling") return;
      const dt = followRef.current.last
        ? Math.min(0.032, Math.max(0.001, (now - followRef.current.last) / 1000))
        : 1 / 60;
      followRef.current.last = now;
      const STIFFNESS = 720;
      const DAMPING = 34; // about 0.63 of critical: a small overshoot, then still
      for (const axis of ["x", "y"] as const) {
        const accel = STIFFNESS * (followRef.current.target[axis] - followRef.current.pos[axis]) - DAMPING * followRef.current.vel[axis];
        followRef.current.vel[axis] += accel * dt;
        followRef.current.pos[axis] += followRef.current.vel[axis] * dt;
      }
      // The strands stretch out over a few frames as the strain builds.
      glueRef.current.shown += (glueRef.current.target - glueRef.current.shown) * Math.min(1, dt * 16);
      draw(followRef.current.pos);
      // Past most of the way, the adhesive gives up on its own.
      if (liftedRef.current > Math.max(0.75, tearThreshold)) {
        tearInHand();
        return;
      }
      const settled =
        Math.hypot(followRef.current.target.x - followRef.current.pos.x, followRef.current.target.y - followRef.current.pos.y) < 0.05 &&
        Math.hypot(followRef.current.vel.x, followRef.current.vel.y) < 0.5 &&
        Math.abs(glueRef.current.target - glueRef.current.shown) < 0.01;
      if (!settled) followRef.current.raf = requestAnimationFrame(stepFollow);
    };

    /**
     * A small tap of haptic feedback on phones that support it, for a peel by touch only:
     * a tick each time the glue gives, and a firmer double pulse when the seal tears.
     */
    const buzz = (pointerType: string, pattern: number | number[]) => {
      if (pointerType !== "touch" || typeof navigator === "undefined" || !("vibrate" in navigator)) return;
      try {
        navigator.vibrate(pattern);
      } catch {
        // Vibration is a nicety; some browsers refuse it outright.
      }
    };

    const kickFollow = () => {
      if (followRef.current.raf !== null) return;
      // The first frame steps by one frame's worth; stepFollow times the rest.
      followRef.current.last = 0;
      followRef.current.raf = requestAnimationFrame(stepFollow);
    };

    /**
     * Each time the adhesive lets go it gives with a tiny shudder through the button,
     * layered over whatever else the button is doing.
     */
    const shudder = (strength: number) => {
      const now = performance.now();
      if (now - followRef.current.lastShudder < 55) return;
      followRef.current.lastShudder = now;
      const a = (0.35 + 0.45 * strength).toFixed(2);
      const b = (0.25 + 0.3 * strength).toFixed(2);
      play(
        buttonRef.current,
        [
          { transform: "translate(0, 0)" },
          { transform: `translate(${a}px, -${b}px)`, offset: 0.2 },
          { transform: `translate(-${b}px, ${b}px)`, offset: 0.5 },
          { transform: `translate(${(+b / 2).toFixed(2)}px, 0)`, offset: 0.78 },
          { transform: "translate(0, 0)" },
        ],
        { duration: 120, composite: "add" },
      );
    };

    const stopEscape = () => {
      if (escapeRef.current) window.removeEventListener("keydown", escapeRef.current);
      escapeRef.current = null;
    };

    /**
     * The pull has lifted so much that the adhesive gives up while the hand still holds
     * the seal. The peel is over, so Escape is let go; the pointer is still down, and
     * its release (see endDrag) is the end of this peel rather than a press.
     */
    const tearInHand = () => {
      const drag = dragRef.current;
      if (!drag) return;
      buzz(drag.pointerType, TEAR_BUZZ);
      stopEscape();
      dragRef.current = null;
      tornPointerRef.current = drag.pointerId;
      dragEndedAtRef.current = performance.now();
      tearOff();
    };

    /**
     * Escape mid-peel: the hand lets go, however far the label has come, and it lays back
     * down exactly as it does when released early. The click the eventual release would
     * fire is swallowed, so it doesn't also tug the corner.
     */
    const cancelPeel = (swallowClick = true) => {
      stopEscape();
      if (!dragRef.current || stateRef.current !== "peeling") return;
      dragRef.current = null;
      dragEndedAtRef.current = performance.now();
      swallowClickRef.current = swallowClick;
      glueRef.current = { target: 0, shown: 0 };
      stopFollow();
      go("sealed");
      springTo(restTarget(), true);
      releaseTension();
      squash(0.035, 70, 340);
    };

    const cancelPeelRef = useLatest(cancelPeel);
    // Hidden (by Suspense or Activity) or removed mid-peel, the hand is gone and the
    // pointer capture with it: lay the seal back down rather than leave it half-held.
    React.useLayoutEffect(() => () => cancelPeelRef.current(false), [cancelPeelRef]);
    // Disabled mid-peel: the pull stops there and the seal lays back down.
    React.useLayoutEffect(() => {
      if (disabled) cancelPeelRef.current(false);
    }, [disabled, cancelPeelRef]);

    const handlePointerDown = (event: React.PointerEvent<HTMLButtonElement>) => {
      onPointerDown?.(event);
      swallowClickRef.current = false;
      // The same pointer pressing again means its release was never seen; another
      // finger landing doesn't end the first one's peel.
      if (tornPointerRef.current === event.pointerId) tornPointerRef.current = null;
      if (disabled || stateRef.current !== "sealed" || !isTab(event.target)) return;
      if (event.pointerType === "mouse" && event.button !== 0) return;
      animRef.current?.stop();
      if (flickTimerRef.current !== null) window.clearTimeout(flickTimerRef.current);
      stopSealGlare();
      event.currentTarget.setPointerCapture?.(event.pointerId);
      // Anticipation: the fingers pinch the corner, snapping it up a touch before the pull,
      // and the button gives a little under the grip.
      const pinch = reduceMotion ? qRef.current : pose({ x: -15, y: 13 });
      if (!reduceMotion) tweenTo(pinch, { duration: 0.09, ease: "easeOut" });
      squash(0.025, 0, 220);
      dragRef.current = {
        start: { x: event.clientX, y: event.clientY },
        from: { ...pinch },
        pointerId: event.pointerId,
        pointerType: event.pointerType,
      };
      glueRef.current = { target: 0, shown: 0 };
      stopFollow();
      followRef.current.held = Math.hypot(pinch.x, pinch.y);
      followRef.current.pos = { ...qRef.current };
      followRef.current.target = { ...pinch };
      followRef.current.vel = { x: 0, y: 0 };
      go("peeling");
      stopEscape();
      escapeRef.current = (key: KeyboardEvent) => {
        if (key.key !== "Escape") return;
        key.preventDefault();
        cancelPeel();
      };
      window.addEventListener("keydown", escapeRef.current);
    };

    /**
     * The light above the button tilts towards the pointer: the top-down light turns
     * a few degrees left or right, so the lit side follows the hand, as if the button
     * were turning slightly towards a lamp. The angle rides a soft spring, so it
     * glides after the pointer instead of sticking to it.
     */
    const LIGHT_TILT = 6;
    const [lightTilt] = React.useState(() => motionValue(0));
    React.useEffect(
      () =>
        lightTilt.on("change", (tilt) =>
          buttonRef.current?.style.setProperty("--light-angle", `${(180 + tilt).toFixed(2)}deg`),
        ),
      [lightTilt],
    );
    const tiltFor = (event: React.PointerEvent<HTMLButtonElement>) => {
      const rect = event.currentTarget.getBoundingClientRect();
      if (!rect.width) return 0;
      const across = Math.max(-1, Math.min(1, ((event.clientX - rect.left) / rect.width) * 2 - 1));
      return across * LIGHT_TILT;
    };
    const tiltLight = (tilt: number) =>
      animate(
        lightTilt,
        tilt,
        reduceMotion ? { duration: 0 } : { type: "spring", stiffness: 120, damping: 20, restDelta: 0.01 },
      );
    const trackLight = (event: React.PointerEvent<HTMLButtonElement>) => {
      if (event.pointerType === "touch" || stateRef.current !== "armed") return;
      tiltLight(tiltFor(event));
    };

    const handlePointerMove = (event: React.PointerEvent<HTMLButtonElement>) => {
      onPointerMove?.(event);
      trackLight(event);
      const drag = dragRef.current;
      if (!drag || drag.pointerId !== event.pointerId || stateRef.current !== "peeling") return;
      const dx = event.clientX - drag.start.x;
      const dy = event.clientY - drag.start.y;
      // Where the hand wants the corner (it can only be pulled left and down).
      const want = { x: Math.min(drag.from.x + dx, 0), y: Math.max(drag.from.y + dy, 0) };
      if (reduceMotion) {
        draw(want);
      } else {
        if (animRef.current) {
          // The hand takes over from the pinch, from wherever the corner is now.
          animRef.current.stop();
          animRef.current = null;
          followRef.current.pos = { ...qRef.current };
        }
        // Catch and release: the adhesive holds the peel line while the paper stretches
        // a little towards the hand; once the pull builds past what the glue can hold,
        // it lets go in one step, and the spring snaps the corner after it.
        const wantLen = Math.hypot(want.x, want.y);
        const STEP = 6 * k * followRef.current.grip;
        if (wantLen <= followRef.current.held || wantLen < 1) {
          // Easing off lays the paper back down freely.
          followRef.current.held = wantLen;
          followRef.current.target = want;
          glueRef.current.target = 0;
        } else {
          const excess = wantLen - followRef.current.held;
          if (excess > STEP) {
            followRef.current.held = wantLen;
            followRef.current.target = want;
            followRef.current.grip = 0.65 + Math.random() * 0.7;
            // The glue lets go: its strands snap at once.
            glueRef.current.target = 0;
            glueRef.current.shown = 0;
            shudder(Math.min(1, excess / (STEP * 3)));
            buzz(drag.pointerType, 8);
          } else {
            const reach = (followRef.current.held + excess * 0.3) / wantLen;
            followRef.current.target = { x: want.x * reach, y: want.y * reach };
            glueRef.current.target = excess / STEP;
          }
        }
        kickFollow();
      }
      if (size) {
        // The pull on the top-right corner leans the button towards the hand: the
        // torque of the pull about its centre, growing as more adhesive lets go.
        const grip = 0.5 + liftedRef.current;
        const torque = ((size.w / 2) * dy + (size.h / 2) * dx) / (size.w * size.h);
        const clamp = (value: number, max: number) => Math.max(-max, Math.min(max, value));
        setTension(clamp(torque * 7 * grip, 2.4), clamp(dx * 0.035 * grip, 3.5), clamp(dy * 0.035 * grip, 3));
      }
      // Past most of the way, the adhesive gives up on its own.
      if (reduceMotion && liftedRef.current > Math.max(0.75, tearThreshold)) tearInHand();
    };

    const endDrag = (event: React.PointerEvent<HTMLButtonElement>) => {
      // After an Escape, this release's click is swallowed; any later one goes through.
      if (swallowClickRef.current) window.setTimeout(() => (swallowClickRef.current = false), 0);
      if (tornPointerRef.current === event.pointerId) {
        // The seal already tore in the hand: this release (and its click) ends that peel.
        tornPointerRef.current = null;
        dragEndedAtRef.current = performance.now();
        return;
      }
      const drag = dragRef.current;
      if (!drag || drag.pointerId !== event.pointerId) return;
      stopEscape();
      dragRef.current = null;
      dragEndedAtRef.current = performance.now();
      // Letting go releases the strain on the glue.
      glueRef.current = { target: 0, shown: 0 };
      // Judge the release from where the hand let go, not where the trailing corner is.
      if (followRef.current.raf !== null) draw(followRef.current.target);
      stopFollow();
      if (liftedRef.current >= tearThreshold) {
        buzz(drag.pointerType, TEAR_BUZZ);
        tearOff();
      } else {
        // Let go too early: the seal slaps back down with a flutter, the button
        // swings back from the pull and takes the slap.
        go("sealed");
        springTo(restTarget(), true);
        releaseTension();
        squash(0.035, 70, 340);
      }
    };

    const handlePointerEnter = (event: React.PointerEvent<HTMLButtonElement>) => {
      onPointerEnter?.(event);
      if (event.pointerType === "touch") return;
      // The light fades in already turned towards the pointer, rather than swinging over.
      if (stateRef.current === "armed") lightTilt.jump(tiltFor(event));
      overButtonRef.current = true;
      if (stateRef.current === "sealed" && !disabled) {
        springTo(restTarget());
        sweepSealGlare(0);
      }
    };

    const handlePointerLeave = (event: React.PointerEvent<HTMLButtonElement>) => {
      onPointerLeave?.(event);
      overButtonRef.current = false;
      overTabRef.current = false;
      tiltLight(0);
      if (stateRef.current === "sealed") springTo(pose(REST));
    };

    const handleClick = (event: React.MouseEvent<HTMLElement>) => {
      // event.timeStamp runs on the same clock as performance.now().
      if (swallowClickRef.current || event.timeStamp - dragEndedAtRef.current < 80) {
        swallowClickRef.current = false;
        event.preventDefault();
        return;
      }
      const current = stateRef.current;
      if (current === "armed") {
        onClick?.(event as React.MouseEvent<HTMLButtonElement>);
        // The lid has just slammed shut on press. The bin squashes with the slam,
        // hops, and lands; the label is pulled in towards it a beat later (overlap).
        play(
          iconRef.current,
          [
            { transform: "translateY(0) scale(1, 1)", easing: "cubic-bezier(0.3, 0, 0.3, 1)" },
            { transform: "translateY(1px) scale(1.14, 0.8)", offset: 0.22, easing: "cubic-bezier(0.2, 0.7, 0.4, 1)" },
            { transform: "translateY(-3px) scale(0.92, 1.1)", offset: 0.5, easing: "cubic-bezier(0.5, 0, 0.9, 0.6)" },
            { transform: "translateY(0) scale(1.06, 0.94)", offset: 0.74, easing: "ease-out" },
            { transform: "translateY(0) scale(1, 1)" },
          ],
          { duration: 520 },
        );
        play(
          labelRef.current,
          [
            { transform: "translateX(0) scaleX(1)", easing: "cubic-bezier(0.4, 0, 0.6, 1)" },
            { transform: "translateX(-5px) scaleX(0.92)", offset: 0.35, easing: "cubic-bezier(0.3, 0.7, 0.4, 1)" },
            { transform: "translateX(1px) scaleX(1.01)", offset: 0.72, easing: "ease-in-out" },
            { transform: "translateX(0) scaleX(1)" },
          ],
          { duration: 460, delay: 60 },
        );
        if (resealAfter > 0) {
          resealAtRef.current = event.timeStamp + resealAfter;
          go("fired");
        }
        return;
      }
      event.preventDefault();
      if (current !== "sealed") return;
      // Keyboard activation (detail 0) peels the seal off; a plain click only
      // tugs at the tab to show where to grab.
      if (event.detail === 0) {
        tearOff();
      } else if (!reduceMotion) {
        tug();
      }
    };

    /** A tug at the corner, as if flicked: it springs up past the hover lift and flutters back. */
    const tug = () => {
      tweenTo(pose({ x: -17, y: 15 }), { duration: 0.13, ease: "easeOut" }).finished.then(() => {
        if (stateRef.current === "sealed") springTo(restTarget(), true);
      });
    };

    /**
     * Touch screens have no hover, so the corner never lifts to invite a grab. The first
     * time the button is mostly in view, it tugs once to show where the handle is.
     */
    const hintTouchRef = useLatest(() => {
      if (stateRef.current === "sealed" && !disabled && !dragRef.current) tug();
    });
    React.useEffect(() => {
      const node = buttonRef.current;
      if (!node || reduceMotion || typeof IntersectionObserver === "undefined") return;
      if (!window.matchMedia("(hover: none)").matches) return;
      let timer: number | null = null;
      const observer = new IntersectionObserver(
        ([entry]) => {
          if (!entry?.isIntersecting) return;
          observer.disconnect();
          // A beat after it settles into view, so the eye has landed on it first.
          timer = window.setTimeout(() => hintTouchRef.current(), 500);
        },
        { threshold: 0.75 },
      );
      observer.observe(node);
      return () => {
        observer.disconnect();
        if (timer !== null) window.clearTimeout(timer);
      };
    }, [reduceMotion, hintTouchRef]);

    /** Keyboard focus lifts the corner as a hover does; a focus from a click doesn't. */
    const handleFocus = (event: React.FocusEvent<HTMLButtonElement>) => {
      onFocus?.(event);
      if (!event.currentTarget.matches(":focus-visible")) return;
      focusedRef.current = true;
      if (stateRef.current === "sealed" && !disabled) {
        springTo(restTarget());
        sweepSealGlare(0);
      }
    };
    const handleBlur = (event: React.FocusEvent<HTMLButtonElement>) => {
      onBlur?.(event);
      if (!focusedRef.current) return;
      focusedRef.current = false;
      if (stateRef.current === "sealed") springTo(restTarget());
    };

    const sealed = state === "sealed" || state === "peeling" || state === "tearing";
    const sealVisible = state !== "armed" && state !== "fired";
    const live = state === "armed" && !disabled;

    // Seal layout, in the seal's own pixel space.
    const cy = size ? size.h / 2 : 16;
    /** Corner radius of the seal: the button's radius less the inset, so the two run parallel. */
    const rx = 8 * k;
    /** Roundel radius and centre. */
    const orb = 8 * k;
    const emblemX = 16 * k;
    const labelX = 30 * k;
    const labelSize = 13 * tk;
    const stubWidth = 50 * tk;
    const stubX = size ? size.w - stubWidth : 0;
    // Drop the serial stub rather than let it crowd a long label on a narrow button.
    const showStub = size ? labelX + sealLabel.length * labelSize * 0.54 + 10 < stubX : false;
    const labelCenterX = size ? (labelX - 4 * k + size.w - 8 * k) / 2 : 0;

    /**
     * The security print on the back, as one repeating tile: two crossing guilloche
     * waves like the fine line work on a banknote, then a staggered grid of light,
     * widely spaced VOID lettering and small "void" marks (a circle struck through).
     */
    const tileW = 34 * tk;
    const tileH = 17 * tk;
    const voidSize = 5.2 * tk;
    const voidTile = (ink: string) => {
      const wave = (cy: number, amp: number) =>
        `M 0 ${cy} Q ${tileW / 4} ${cy - amp * 2} ${tileW / 2} ${cy} Q ${(tileW * 3) / 4} ${cy + amp * 2} ${tileW} ${cy}`;
      const amp = 1.5 * tk;
      // Waves sit between the rows (and on the tile's edge, drawn twice so it wraps).
      const waves = [tileH / 2, 0, tileH].flatMap((cy) => [wave(cy, amp), wave(cy, -amp)]);
      const word = (x: number, y: number) => (
        <text
          key={`w${x}-${y}`}
          x={x}
          y={y}
          fill={ink}
          dominantBaseline="central"
          style={{ fontSize: voidSize, fontWeight: 700, letterSpacing: "0.22em" }}
        >
          VOID
        </text>
      );
      const mark = (x: number, y: number) => {
        const r = 1.9 * tk;
        const d = r * 0.7;
        return (
          <g key={`m${x}-${y}`} fill="none" stroke={ink} strokeWidth={0.55 * tk}>
            <circle cx={x} cy={y} r={r} />
            <line x1={x - d} y1={y + d} x2={x + d} y2={y - d} strokeLinecap="round" />
          </g>
        );
      };
      const row1 = tileH * 0.25;
      const row2 = tileH * 0.75;
      return (
        <>
          <g fill="none" stroke={ink} strokeWidth={0.3 * tk} opacity="0.55">
            {waves.map((d, index) => (
              <path key={index} d={d} />
            ))}
          </g>
          {word(tileW * 0.06, row1)}
          {mark(tileW * 0.83, row1)}
          {mark(tileW * 0.33, row2)}
          {word(tileW * 0.56, row2)}
          {word(tileW * 0.56 - tileW, row2)}
        </>
      );
    };
    /** The pull tab at the dog-ear carries no adhesive, so no VOID within this radius. */
    const tabRadius = 15 * k;
    // The flap is the seal mirrored across the fold, which would mirror the VOID print
    // too. Pre-flip it across the usual fold, so it reads true as the corner is pulled
    // down and to the left, and turns with the paper from there.
    const flip = (() => {
      const len = Math.hypot(0.82, 0.57);
      const ux = -0.82 / len;
      const uy = 0.57 / len;
      return `matrix(${(1 - 2 * ux * ux).toFixed(4)} ${(-2 * ux * uy).toFixed(4)} ${(-2 * ux * uy).toFixed(4)} ${(1 - 2 * uy * uy).toFixed(4)} 0 0)`;
    })();

    /**
     * The printed security frame: a line of microtext running round the label just
     * inside its edge, like the border on a banknote, with a hairline inside it.
     * Its path starts and ends at the top-right corner, so the seam sits under the dog-ear.
     */
    const frameInset = 2.7 * k;
    const frameRadius = Math.max(rx - frameInset, 0.5);
    const frameText = "SECURITY SEAL · VOID IF REMOVED · ";
    const microSize = 2.35 * tk;
    const frameRule = frameInset + 2.05 * tk;
    const frame = size
      ? (() => {
          const { w, h } = size;
          const d = frameInset;
          const r = frameRadius;
          const path = [
            `M ${w - d - r} ${d}`,
            `A ${r} ${r} 0 0 1 ${w - d} ${d + r}`,
            `L ${w - d} ${h - d - r}`,
            `A ${r} ${r} 0 0 1 ${w - d - r} ${h - d}`,
            `L ${d + r} ${h - d}`,
            `A ${r} ${r} 0 0 1 ${d} ${h - d - r}`,
            `L ${d} ${d + r}`,
            `A ${r} ${r} 0 0 1 ${d + r} ${d}`,
            `Z`,
          ].join(" ");
          const length = 2 * (w - 2 * d - 2 * r) + 2 * (h - 2 * d - 2 * r) + 2 * Math.PI * r;
          // Repeat the phrase a whole number of times, then stretch it to close the loop.
          const unit = frameText.length * microSize * 0.74;
          const repeats = Math.max(1, Math.round(length / unit));
          return { path, length, text: frameText.repeat(repeats) };
        })()
      : null;

    return (
      <Button
        ref={setButtonRef}
        type={type}
        disabled={disabled}
        data-state={state}
        onClick={handleClick}
        onPointerDown={handlePointerDown}
        onPointerMove={handlePointerMove}
        onPointerUp={(event) => {
          onPointerUp?.(event);
          endDrag(event);
        }}
        onPointerCancel={(event) => {
          onPointerCancel?.(event);
          // The browser took the gesture away (a scroll, a system swipe): the peel was
          // never finished, so the seal lays back down. No click follows a cancel.
          if (tornPointerRef.current === event.pointerId) tornPointerRef.current = null;
          if (dragRef.current?.pointerId === event.pointerId) cancelPeel(false);
        }}
        onKeyDown={(event) => {
          onKeyDown?.(event);
          // Enter clicks on every key repeat. One held press must not peel the seal and
          // then go on to fire the action: that takes a fresh press.
          if (event.key === "Enter" && event.repeat) event.preventDefault();
        }}
        onPointerEnter={handlePointerEnter}
        onPointerLeave={handlePointerLeave}
        onFocus={handleFocus}
        onBlur={handleBlur}
        className={cn(
          "group/seal relative isolate inline-flex h-12 min-w-64 items-center justify-center rounded-[13.5px] px-5 text-[15px] font-medium tracking-[-0.01em] text-neutral-100 outline-none select-none",
          // Graded black with a soft light from above, a crisp black edge and a layered lift.
          "bg-[radial-gradient(120%_100%_at_50%_0%,rgb(255_255_255/0.07),transparent_60%),linear-gradient(to_bottom,#222224,#111113)]",
          // On a light page the lift is softer; the dark page needs the deeper shadow to read.
          "shadow-[0_0_0_1px_rgb(0_0_0/0.85),inset_0_1px_0_rgb(255_255_255/0.1),0_1px_1px_rgb(0_0_0/0.16),0_2px_4px_-1px_rgb(0_0_0/0.12),0_8px_16px_-6px_rgb(0_0_0/0.2)]",
          "dark:shadow-[0_0_0_1px_rgb(0_0_0/0.85),inset_0_1px_0_rgb(255_255_255/0.1),0_1px_1px_rgb(0_0_0/0.3),0_2px_4px_-1px_rgb(0_0_0/0.25),0_8px_16px_-6px_rgb(0_0_0/0.35)]",
          // Squash and stretch happen low down, as if the button were pressed into the page.
          "origin-[50%_80%]",
          // Release overshoots into a stretch (taller, narrower) before settling: a jelly
          // follow-through. Presses override this with a quick ease-out squash.
          "transition-[scale,box-shadow] duration-500 ease-[cubic-bezier(0.3,1.9,0.45,1)] motion-reduce:transition-none",
          "focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-background",
          "disabled:cursor-not-allowed disabled:opacity-50",
          // Thumbing the seal itself (not the tab) squashes it a little.
          state === "sealed" &&
            !disabled &&
            "active:scale-x-[1.012] active:scale-y-[0.955] active:duration-100 active:ease-out motion-reduce:active:scale-100",
          live
            ? [
                "cursor-pointer",
                // Hover lifts: a deeper shadow and a brighter top edge.
                "hover:shadow-[0_0_0_1px_rgb(0_0_0/0.85),inset_0_1px_0_rgb(255_255_255/0.14),0_1px_1px_rgb(0_0_0/0.16),0_3px_6px_-1px_rgb(0_0_0/0.16),0_12px_22px_-8px_rgb(0_0_0/0.28)]",
                "dark:hover:shadow-[0_0_0_1px_rgb(0_0_0/0.85),inset_0_1px_0_rgb(255_255_255/0.14),0_1px_1px_rgb(0_0_0/0.3),0_3px_6px_-1px_rgb(0_0_0/0.3),0_12px_22px_-8px_rgb(0_0_0/0.5)]",
                // Press squashes: wider and flatter, and the lift collapses to a contact shadow.
                "active:scale-x-[1.03] active:scale-y-[0.9] active:duration-100 active:ease-out motion-reduce:active:scale-100",
                "active:shadow-[0_0_0_1px_rgb(0_0_0/0.85),inset_0_1px_0_rgb(255_255_255/0.05),inset_0_1px_3px_rgb(0_0_0/0.35),0_0_1px_rgb(0_0_0/0.3)]",
              ]
            : "cursor-default",
          className,
        )}
        {...props}
      >
        {/* Hairline border: bright where the light hits the top edge, fading towards the bottom. */}
        <span
          aria-hidden
          className={cn(
            "pointer-events-none absolute inset-0 -z-10 rounded-[inherit] p-px opacity-80 transition-opacity duration-200 [mask-composite:exclude] [mask:linear-gradient(#000_0_0)_content-box,linear-gradient(#000_0_0)]",
            live && "group-hover/seal:opacity-100 group-active/seal:opacity-60",
          )}
          style={{
            background:
              "linear-gradient(var(--light-angle, 180deg), rgb(255 255 255 / 0.24), rgb(255 255 255 / 0.07) 45%, rgb(255 255 255 / 0.03))",
          }}
        />
        {/*
          Hover light: a soft wash from the top edge, a straight top-down gradient whose
          angle tilts a few degrees towards the pointer. Pressing pushes the button out of it.
        */}
        <span
          aria-hidden
          className={cn(
            "pointer-events-none absolute inset-0 -z-10 rounded-[inherit] opacity-0 transition-opacity duration-300 ease-out",
            live &&
              "group-hover/seal:opacity-100 group-hover/seal:duration-200 group-active/seal:opacity-0 group-active/seal:duration-75",
          )}
          style={{
            background:
              "linear-gradient(var(--light-angle, 180deg), rgb(255 255 255 / 0.085), rgb(255 255 255 / 0.03) 42%, transparent 72%)",
          }}
        />

        {/* Dormant under the seal, awake once it is torn off, spent after it fires. */}
        <span
          className={cn(
            "inline-flex items-center gap-2.5 transition-opacity duration-300 [text-shadow:0_1px_0_rgb(0_0_0/0.45)]",
            state === "armed" ? "opacity-100" : "opacity-35",
          )}
          style={{ transitionTimingFunction: EASE_OUT }}
        >
          <span ref={iconRef} className="inline-flex origin-bottom">
            <DustbinIcon
              live={live}
              className={cn(
                "size-[17px] shrink-0 text-neutral-300 transition-colors duration-200",
                live && "group-hover/seal:text-red-300 group-focus-visible/seal:text-red-300",
              )}
            />
          </span>
          <span ref={labelRef} className="inline-block origin-left">
            {children}
          </span>
        </span>

        {/* The glare, as it crosses the button when it comes alive. */}
        <span aria-hidden className="pointer-events-none absolute inset-0 overflow-hidden rounded-[inherit]">
          <span
            ref={liveGlareRef}
            className="absolute inset-y-0 left-0 w-1/3 bg-linear-to-r from-transparent via-white/20 to-transparent opacity-0"
          />
        </span>
        <span className="sr-only">{sealed ? ` (sealed: ${sealLabel})` : ""}</span>

        {/* Server render and first paint, before the seal area is measured. */}
        {!size && sealVisible ? (
          <span
            aria-hidden
            className="pointer-events-none absolute inset-[3px] rounded-[10.5px] bg-linear-to-b from-[#fdfdfd] via-[#eef0f2] to-[#d4d8dd] shadow-[0_0.5px_0_rgb(0_0_0/0.6),0_1px_1.5px_rgb(0_0_0/0.35)]"
          />
        ) : null}

        {/* The shadow a fresh seal casts as it is pressed on. */}
        <span
          ref={landShadowRef}
          aria-hidden
          className="pointer-events-none absolute inset-[3px] origin-left rounded-[10.5px] bg-black opacity-0"
          style={{ display: "none" }}
        />

        {size ? (
          <svg
            ref={overlayRef}
            aria-hidden
            width={size.w}
            height={size.h}
            viewBox={`0 0 ${size.w} ${size.h}`}
            className={cn(
              // Once torn off, the seal's flight leaves it at zero opacity; it stays mounted
              // (not hidden) so that flight can finish while the button is already live.
              "pointer-events-none absolute top-[3px] left-[3px] overflow-visible",
            )}
          >
            <defs>
              <clipPath id={`${id}-stuck`}>
                <polygon ref={stuckClipRef} points={`0,0 ${size.w},0 ${size.w},${size.h} 0,${size.h}`} />
              </clipPath>
              <polygon ref={liftShapeRef} id={`${id}-lift`} points="0,0" />
              {/* Satin pearl-silver, lit from above. */}
              <linearGradient id={`${id}-front`} x1="0" y1="0" x2="0" y2={size.h} gradientUnits="userSpaceOnUse">
                <stop offset="0" stopColor="#fdfdfd" />
                <stop offset="0.45" stopColor="#eef0f2" />
                <stop offset="0.82" stopColor="#e0e3e7" />
                <stop offset="1" stopColor="#d4d8dd" />
              </linearGradient>
              {/* One soft sheen across the satin. */}
              <linearGradient id={`${id}-sheen`} x1="0" y1="0" x2={size.w} y2={size.h * 1.6} gradientUnits="userSpaceOnUse">
                <stop offset="0.18" stopColor="#fff" stopOpacity="0" />
                <stop offset="0.32" stopColor="#fff" stopOpacity="0.55" />
                <stop offset="0.46" stopColor="#fff" stopOpacity="0" />
              </linearGradient>
              {/* Fine grain, so the label reads as a material rather than a flat fill. */}
              <filter id={`${id}-grain`} x="0" y="0" width="100%" height="100%">
                <feTurbulence type="fractalNoise" baseFrequency="1.1" numOctaves="2" stitchTiles="stitch" result="noise" />
                <feColorMatrix in="noise" type="matrix" values="0 0 0 0 0  0 0 0 0 0  0 0 0 0 0  0 0 0 0.9 0" result="grain" />
                <feComposite in="grain" in2="SourceAlpha" operator="in" />
              </filter>
              {/*
                Brushed foil: long horizontal streaks, some lighter and some darker, as on
                metallised film. The shimmer below shares the same noise, so its light runs
                along the very streaks it crosses.
              */}
              <filter id={`${id}-brush`} x="0" y="0" width="100%" height="100%" colorInterpolationFilters="sRGB">
                <feTurbulence type="fractalNoise" baseFrequency={BRUSH_FREQUENCY} numOctaves="3" seed="7" result="noise" />
                <feColorMatrix in="noise" type="matrix" values="0 0 0 0 0  0 0 0 0 0  0 0 0 0 0  3 0 0 0 -1.5" result="dark" />
                <feColorMatrix in="noise" type="matrix" values="0 0 0 0 1  0 0 0 0 1  0 0 0 0 1  -3 0 0 0 1.5" result="light" />
                <feMerge>
                  <feMergeNode in="dark" />
                  <feMergeNode in="light" />
                </feMerge>
                <feComposite in2="SourceAlpha" operator="in" />
              </filter>
              <filter
                id={`${id}-glare-brush`}
                filterUnits="userSpaceOnUse"
                x="0"
                y="0"
                width={size.w}
                height={size.h}
                colorInterpolationFilters="sRGB"
              >
                <feTurbulence type="fractalNoise" baseFrequency={BRUSH_FREQUENCY} numOctaves="3" seed="7" result="noise" />
                {/* The noise sits close to 0.5, so a steep ramp round it breaks the light into streaks. */}
                <feColorMatrix in="noise" type="matrix" values="0 0 0 0 0  0 0 0 0 0  0 0 0 0 0  -8 0 0 0 5.2" result="streaks" />
                <feComposite in="SourceGraphic" in2="streaks" operator="in" />
              </filter>
              {/* Holographic foil: two crossed spectra and a lit top-left. */}
              <linearGradient
                ref={holoRef}
                id={`${id}-holo-a`}
                x1={emblemX - orb}
                y1={cy - orb}
                x2={emblemX + orb}
                y2={cy + orb}
                gradientUnits="userSpaceOnUse"
              >
                <stop offset="0" stopColor="#f9d3e3" />
                <stop offset="0.25" stopColor="#d2dcfb" />
                <stop offset="0.5" stopColor="#c8efde" />
                <stop offset="0.75" stopColor="#fbefc4" />
                <stop offset="1" stopColor="#e6d3f5" />
              </linearGradient>
              <linearGradient
                id={`${id}-holo-b`}
                x1={emblemX + orb}
                y1={cy - orb}
                x2={emblemX - orb}
                y2={cy + orb}
                gradientUnits="userSpaceOnUse"
              >
                <stop offset="0" stopColor="#cdeaf7" stopOpacity="0.9" />
                <stop offset="0.5" stopColor="#ffffff" stopOpacity="0" />
                <stop offset="1" stopColor="#f6d8c9" stopOpacity="0.9" />
              </linearGradient>
              <radialGradient id={`${id}-holo-light`} cx="0.32" cy="0.26" r="0.7">
                <stop offset="0" stopColor="#fff" stopOpacity="0.9" />
                <stop offset="0.55" stopColor="#fff" stopOpacity="0.15" />
                <stop offset="1" stopColor="#fff" stopOpacity="0" />
              </radialGradient>
              {/* The glare band: a white core with faint spectral edges, like light on foil. */}
              <linearGradient id={`${id}-glare`} x1="0" y1="0" x2="1" y2="0">
                <stop offset="0" stopColor="#fff" stopOpacity="0" />
                <stop offset="0.3" stopColor="#cfe6ff" stopOpacity="0.35" />
                <stop offset="0.5" stopColor="#fff" stopOpacity="0.85" />
                <stop offset="0.7" stopColor="#ffd9ea" stopOpacity="0.35" />
                <stop offset="1" stopColor="#fff" stopOpacity="0" />
              </linearGradient>
              <clipPath id={`${id}-round`}>
                <rect width={size.w} height={size.h} rx={rx} />
              </clipPath>
              {/*
                The adhesive side: a frosted, slightly cool coating, brightest at the crease
                where the curl catches the light and shading off towards the tip.
              */}
              <linearGradient ref={backGradRef} id={`${id}-back`} gradientUnits="userSpaceOnUse">
                <stop offset="0" stopColor="#ffffff" />
                <stop offset="0.3" stopColor="#eef0f3" />
                <stop offset="0.75" stopColor="#dde1e6" />
                <stop offset="1" stopColor="#c8cdd4" />
              </linearGradient>
              {/* The security print on the back, in a soft security red. */}
              <pattern id={`${id}-void`} width={tileW} height={tileH} patternUnits="userSpaceOnUse" patternTransform={flip}>
                {voidTile("#b84a40")}
              </pattern>
              {/* No adhesive on the pull tab: the VOID print fades out round the dog-ear. */}
              <radialGradient id={`${id}-tab-fade`} cx={size.w} cy="0" r={tabRadius} gradientUnits="userSpaceOnUse">
                <stop offset="0.55" stopColor="#000" />
                <stop offset="1" stopColor="#fff" />
              </radialGradient>
              <mask id={`${id}-tab`} maskUnits="userSpaceOnUse" x={-size.w} y={-size.h * 3} width={size.w * 3} height={size.h * 7}>
                <rect x={-size.w} y={-size.h * 3} width={size.w * 3} height={size.h * 7} fill={`url(#${id}-tab-fade)`} />
              </mask>
              <clipPath id={`${id}-lift-clip`}>
                <use href={`#${id}-lift`} />
              </clipPath>
              {/* Show-through: the front print, seen faintly and diffusely through the stock. */}
              <filter id={`${id}-show`} x="-10%" y="-10%" width="120%" height="120%">
                <feGaussianBlur stdDeviation="0.35" />
                <feColorMatrix type="saturate" values="0" />
              </filter>
              {/*
                The show-through is painted as a fill of the flap's own shape, so the flap's
                box stays exactly what it paints (a preview fits itself to that box).
              */}
              <pattern id={`${id}-show-through`} width={size.w} height={size.h} patternUnits="userSpaceOnUse">
                <g filter={`url(#${id}-show)`} opacity="0.1">
                  <use href={`#${id}-print-label`} />
                  <use href={`#${id}-print-emblem`} />
                  {showStub ? <use href={`#${id}-print-stub`} /> : null}
                  {frame ? <use href={`#${id}-print-frame`} /> : null}
                </g>
              </pattern>
              <filter id={`${id}-crease-blur`} filterUnits="userSpaceOnUse" x={-size.w} y={-size.h} width={size.w * 3} height={size.h * 3}>
                <feGaussianBlur stdDeviation="0.7" />
              </filter>
              <filter id={`${id}-blur`} x="-30%" y="-30%" width="160%" height="160%">
                <feGaussianBlur ref={shadowBlurRef} stdDeviation="1.6" />
              </filter>
              {/*
                The cut edge of the label stock: unseen along the top, it shows as a fine
                darker band along the bottom and round the lower corners, where the edge
                turns away from the light.
              */}
              <linearGradient id={`${id}-edge`} x1="0" y1="0" x2="0" y2="1">
                <stop offset="0.6" stopColor="#1d2128" stopOpacity="0" />
                <stop offset="0.88" stopColor="#1d2128" stopOpacity="0.14" />
                <stop offset="1" stopColor="#1d2128" stopOpacity="0.34" />
              </linearGradient>
              {/* The rounded fold: a shaded turn, then a highlight, fading into the flat back. */}
              <linearGradient ref={foldRollRef} id={`${id}-fold-roll`} gradientUnits="userSpaceOnUse">
                <stop offset="0" stopColor="#5b616b" stopOpacity="0.22" />
                <stop offset="0.3" stopColor="#ffffff" stopOpacity="0.85" />
                <stop offset="0.65" stopColor="#ffffff" stopOpacity="0.25" />
                <stop offset="1" stopColor="#ffffff" stopOpacity="0" />
              </linearGradient>
            </defs>

            {/* Front face: what is still stuck down, sitting on the button with a contact shadow. */}
            <g
              style={{
                filter: "drop-shadow(0 0.5px 0 rgb(0 0 0 / 0.6)) drop-shadow(0 1px 1.5px rgb(0 0 0 / 0.35))",
              }}
            >
              <g clipPath={`url(#${id}-stuck)`}>
                <rect width={size.w} height={size.h} rx={rx} fill={`url(#${id}-front)`} />
                <rect width={size.w} height={size.h} rx={rx} filter={`url(#${id}-grain)`} opacity="0.06" />
                <rect width={size.w} height={size.h} rx={rx} filter={`url(#${id}-brush)`} opacity="0.06" />
                <rect width={size.w} height={size.h} rx={rx} fill={`url(#${id}-sheen)`} />
                {/* Lit top edge, the stock's thickness along the bottom, and a fine outline. */}
                <rect x={rx * 0.75} y="0.5" width={size.w - rx * 1.5} height="0.75" rx="0.375" fill="#fff" />
                <rect
                  x="0.5"
                  y="0.5"
                  width={size.w - 1}
                  height={size.h - 1}
                  rx={rx - 0.5}
                  fill="none"
                  stroke={`url(#${id}-edge)`}
                  strokeWidth="1"
                />
                <rect
                  x="0.25"
                  y="0.25"
                  width={size.w - 0.5}
                  height={size.h - 0.5}
                  rx={rx - 0.25}
                  fill="none"
                  stroke="rgb(0 0 0 / 0.22)"
                  strokeWidth="0.5"
                />

                {/* Printed security frame: microtext round the edge, a hairline inside it. */}
                {frame ? (
                  <g aria-hidden id={`${id}-print-frame`}>
                    <path id={`${id}-frame`} d={frame.path} fill="none" />
                    <text
                      fill="#6f7782"
                      opacity="0.42"
                      dominantBaseline="central"
                      style={{ fontSize: microSize, fontWeight: 600, letterSpacing: "0.06em" }}
                    >
                      <textPath href={`#${id}-frame`} textLength={frame.length - 0.5} lengthAdjust="spacing">
                        {frame.text}
                      </textPath>
                    </text>
                    <rect
                      x={frameRule}
                      y={frameRule}
                      width={size.w - frameRule * 2}
                      height={size.h - frameRule * 2}
                      rx={Math.max(rx - frameRule, 0.5)}
                      fill="none"
                      stroke="#7a828d"
                      strokeOpacity="0.22"
                      strokeWidth="0.4"
                    />
                  </g>
                ) : null}

                {/* Holographic roundel, engraved with fine rings, carrying a padlock. */}
                <g id={`${id}-print-emblem`}>
                <circle cx={emblemX} cy={cy} r={orb} fill={`url(#${id}-holo-a)`} />
                <circle cx={emblemX} cy={cy} r={orb} fill={`url(#${id}-holo-b)`} />
                {[0.3, 0.45, 0.6, 0.75, 0.9].map((r) => (
                  <circle
                    key={r}
                    cx={emblemX}
                    cy={cy}
                    r={r * orb}
                    fill="none"
                    stroke="#fff"
                    strokeOpacity="0.45"
                    strokeWidth="0.3"
                  />
                ))}
                <circle cx={emblemX} cy={cy} r={orb} fill={`url(#${id}-holo-light)`} />
                <circle
                  cx={emblemX}
                  cy={cy}
                  r={orb - 0.4}
                  fill="none"
                  stroke="#fff"
                  strokeOpacity="0.85"
                  strokeWidth="0.6"
                />
                <circle
                  cx={emblemX}
                  cy={cy}
                  r={orb + 0.15}
                  fill="none"
                  stroke="#000"
                  strokeOpacity="0.18"
                  strokeWidth="0.5"
                />
                <SealLock x={emblemX - 0.656 * orb} y={cy - 0.69 * orb} size={1.31 * orb}
                  color="#3a404b"
                  shackleRef={shackleRef}
                />
                </g>

                {/* Label, debossed: a white underprint catches the light below the ink. */}
                {[
                  { dy: 0.8 * tk, fill: "#fff", opacity: 0.8 },
                  { dy: 0, fill: "#15171c", opacity: 1 },
                ].map((layer) => (
                  <text
                    key={layer.fill}
                    id={layer.dy === 0 ? `${id}-print-label` : undefined}
                    x={showStub ? labelX : labelCenterX}
                    y={cy + layer.dy}
                    dominantBaseline="central"
                    textAnchor={showStub ? "start" : "middle"}
                    fill={layer.fill}
                    opacity={layer.opacity}
                    style={{ fontSize: labelSize, fontWeight: 600, letterSpacing: "-0.012em" }}
                  >
                    {sealLabel}
                  </text>
                ))}

                {/* Perforated serial stub on the right. */}
                {showStub ? (
                  <g id={`${id}-print-stub`}>
                    <line
                      x1={stubX + 0.6}
                      x2={stubX + 0.6}
                      y1={frameRule}
                      y2={size.h - frameRule}
                      stroke="#fff"
                      strokeWidth="0.6"
                      strokeDasharray="1.1 1.9"
                    />
                    <line
                      x1={stubX}
                      x2={stubX}
                      y1={frameRule}
                      y2={size.h - frameRule}
                      stroke="rgb(0 0 0 / 0.28)"
                      strokeWidth="0.6"
                      strokeDasharray="1.1 1.9"
                    />
                    <text
                      x={stubX + stubWidth * 0.44}
                      y={cy - 5 * tk}
                      dominantBaseline="central"
                      textAnchor="middle"
                      fill="#8a9099"
                      style={{ fontSize: 5.2 * tk, fontWeight: 600, letterSpacing: "0.2em" }}
                    >
                      SERIAL
                    </text>
                    <text
                      ref={serialRef}
                      x={stubX + stubWidth * 0.44}
                      y={cy + 4 * tk}
                      dominantBaseline="central"
                      textAnchor="middle"
                      fill="#3f4550"
                      style={{
                        fontFamily: "ui-monospace, SFMono-Regular, Menlo, monospace",
                        fontSize: 9.5 * tk,
                        fontWeight: 500,
                        fontVariantNumeric: "tabular-nums",
                      }}
                    >
                      {serialNo}
                    </text>
                  </g>
                ) : null}

                {/* The glare: shimmers across the foil on hover. */}
                <g clipPath={`url(#${id}-round)`} filter={`url(#${id}-glare-brush)`}>
                  <g ref={sealGlareRef} style={{ display: "none", opacity: 0 }}>
                    <rect
                      x={-14 * k}
                      y={-size.h}
                      width={28 * k}
                      height={size.h * 3}
                      transform={`rotate(20 0 ${size.h / 2})`}
                      fill={`url(#${id}-glare)`}
                    />
                  </g>
                </g>
              </g>
            </g>

            {/* Shadow the lifted flap casts onto the seal below it. */}
            <g ref={shadowRef} visibility="hidden" filter={`url(#${id}-blur)`} opacity="0.34">
              <use href={`#${id}-lift`} fill="#000" />
            </g>

            {/*
              The lifted flap, mirrored across the fold. Everything inside is drawn where it
              sits on the seal, so the mirror puts it on the right patch of the back.
            */}
            <g ref={flapRef} visibility="hidden">
              {/* Frosted adhesive coating, with a fine matte grain. */}
              <use href={`#${id}-lift`} fill={`url(#${id}-back)`} />
              <use href={`#${id}-lift`} filter={`url(#${id}-grain)`} opacity="0.07" />
              <g clipPath={`url(#${id}-lift-clip)`}>
                {/* The front print showing through the stock, reversed. */}
                <use href={`#${id}-lift`} fill={`url(#${id}-show-through)`} />
                {/* The security print: faint, as if carried in the adhesive itself. */}
                <use href={`#${id}-lift`} fill={`url(#${id}-void)`} opacity="0.42" mask={`url(#${id}-tab)`} />
                {/* The rounded fold, rolling over into the flat back. */}
                <use href={`#${id}-lift`} fill={`url(#${id}-fold-roll)`} />
                {/* The cut edge: the stock's thickness catches a pale rim. */}
                <use
                  href={`#${id}-lift`}
                  fill="none"
                  stroke="#ffffff"
                  strokeOpacity="0.9"
                  strokeWidth="1.3"
                  strokeLinejoin="round"
                />
              </g>
              <use
                href={`#${id}-lift`}
                fill="none"
                stroke="rgb(0 0 0 / 0.2)"
                strokeWidth="0.45"
                strokeLinejoin="round"
              />
            </g>

            {/* Strands of adhesive stretched across the peel line while the glue holds. */}
            <line
              ref={glueLineRef}
              visibility="hidden"
              stroke="#7d7466"
              strokeDasharray={`${(0.4 * k).toFixed(2)} ${(1.35 * k).toFixed(2)}`}
              strokeLinecap="butt"
            />

            {/* The crease: a soft band of light where the paper curls, and a crisp line on the fold. */}
            <line
              ref={creaseGlowRef}
              visibility="hidden"
              stroke="#ffffff"
              strokeOpacity="0.7"
              strokeWidth="2.4"
              strokeLinecap="round"
              filter={`url(#${id}-crease-blur)`}
            />
            <line
              ref={creaseRef}
              visibility="hidden"
              stroke="rgb(255 255 255 / 0.95)"
              strokeWidth="0.7"
              strokeLinecap="round"
            />

            {/* The twinkle at the dog-ear as a fresh seal settles. */}
            <g
              ref={glintRef}
              style={{ display: "none", filter: "drop-shadow(0 0 2px rgb(255 255 255 / 0.9)) drop-shadow(0 0 5px rgb(200 225 255 / 0.6))" }}
            >
              {[
                { x: size.w - 3 * k, y: 3.5 * k, r: 5.5 * k },
                { x: size.w + 3 * k, y: 10 * k, r: 3 * k },
              ].map((star) => (
                <g key={star.r} transform={`translate(${star.x.toFixed(2)} ${star.y.toFixed(2)})`}>
                  <path
                    data-star
                    d={`M0 ${-star.r} Q0 0 ${star.r} 0 Q0 0 0 ${star.r} Q0 0 ${-star.r} 0 Q0 0 0 ${-star.r}Z`}
                    fill="#fff"
                    opacity="0"
                    style={{ transformBox: "fill-box", transformOrigin: "center" }}
                  />
                </g>
              ))}
            </g>
          </svg>
        ) : null}

        {/* The grab handle: the dog-eared corner. */}
        {sealVisible ? (
          <span
            data-seal-tab
            aria-hidden
            onPointerEnter={(event) => {
              if (event.pointerType === "touch") return;
              overTabRef.current = true;
              if (stateRef.current === "sealed" && !disabled) springTo(pose(HOVER));
            }}
            onPointerLeave={() => {
              overTabRef.current = false;
              if (stateRef.current === "sealed") springTo(restTarget());
            }}
            className={cn(
              "absolute -top-2 -right-2 size-11 touch-none rounded-tr-[15px]",
              disabled ? "cursor-not-allowed" : state === "peeling" ? "cursor-grabbing" : "cursor-grab",
            )}
          />
        ) : null}
      </Button>
    );
  },
);

TamperSealButton.displayName = "TamperSealButton";

export default TamperSealButton;
