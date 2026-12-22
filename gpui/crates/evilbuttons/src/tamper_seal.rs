//! TamperSealButton: a dark action button sealed under a silver tamper-evident
//! security label. Drag the dog-eared corner to peel the label back (its
//! adhesive side reads VOID); past the tear point it rips free and the button
//! underneath comes alive. Clicking it fires the action, and a fresh label with
//! the next serial number is pressed back on.
//!
//! The label is painted with GPUI paths. The peel is a real paper fold: the
//! fold line is the perpendicular bisector between the corner and where it was
//! pulled, everything on the corner's side of it is mirrored across, and the
//! artwork still stuck down is clipped to the part of the label left behind.
//! GPUI's content masks are rectangles, so that clip is laid down in thin
//! horizontal strips; the lifted flap always covers the strip edges.

use gpui::{
    AnyWindowHandle, App, AppContext, Background, Bounds, BoxShadow, ClickEvent, ContentMask,
    Context, Corners, CursorStyle, DispatchPhase, ElementId, FocusHandle, Font, FontWeight, Hsla,
    InteractiveElement, IntoElement, KeyDownEvent, MouseButton, MouseMoveEvent, MouseUpEvent,
    ParentElement, Path, PathBuilder, PathStyle, Pixels, Point, RenderOnce, Rgba, ShapedLine,
    SharedString, StatefulInteractiveElement, StrokeOptions, Styled, Task, TextRun, Window, canvas,
    div, linear_color_stop, linear_gradient, point, prelude::FluentBuilder, px, quad,
    transparent_black,
};
use lyon::tessellation::{LineCap, LineJoin};
use std::{cell::Cell, rc::Rc};

use crate::interaction::{ClickHandler, is_activation_key};
use crate::motion::{Duration, Easing, Instant, Spring, SpringConfig, Transition};
use crate::surface::{ms, paint_focus_ring, rgb_a};

type BreakHandler = Rc<dyn Fn(&mut Window, &mut App)>;

/// A destructive action sealed under a tamper-evident label. Peel the label
/// off by its dog-eared corner to arm the button, then click to fire.
///
/// ```ignore
/// TamperSealButton::new("delete")
///     .label("Delete project")
///     .seal_label("Peel to unlock")
///     .on_seal_break(|_, _| println!("seal broken"))
///     .on_click(|_, _, _| delete_project())
/// ```
#[derive(IntoElement)]
pub struct TamperSealButton {
    id: ElementId,
    label: SharedString,
    seal_label: SharedString,
    serial: u32,
    tear_threshold: f32,
    reseal_after: Duration,
    serial_font: Option<SharedString>,
    disabled: bool,
    on_seal_break: Option<BreakHandler>,
    on_click: Option<ClickHandler>,
}

impl TamperSealButton {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            label: "Delete project".into(),
            seal_label: "Peel to unlock".into(),
            serial: 4213,
            tear_threshold: 0.4,
            reseal_after: ms(1600),
            serial_font: None,
            disabled: false,
            on_seal_break: None,
            on_click: None,
        }
    }

    /// The action label, revealed once the seal is broken. Defaults to "Delete project".
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    /// Text printed on the seal itself. Defaults to "Peel to unlock".
    pub fn seal_label(mut self, label: impl Into<SharedString>) -> Self {
        self.seal_label = label.into();
        self
    }

    /// Serial number printed on the first seal. Every fresh seal counts up by
    /// one. Read once, when the button first renders. Defaults to 4213.
    pub fn serial(mut self, serial: u32) -> Self {
        self.serial = serial;
        self
    }

    /// Share of the seal (0–1) that must be lifted on release for it to tear
    /// free. Lifting past 75% (or past the threshold, if higher) always tears.
    /// Defaults to 0.4.
    pub fn tear_threshold(mut self, threshold: f32) -> Self {
        self.tear_threshold = threshold;
        self
    }

    /// How long after a click before a fresh seal is pressed back on.
    /// `Duration::ZERO` stays unsealed. Defaults to 1.6s.
    pub fn reseal_after(mut self, reseal_after: Duration) -> Self {
        self.reseal_after = reseal_after;
        self
    }

    /// Font family for the serial number, e.g. your monospace font. Inherits by default.
    pub fn serial_font(mut self, family: impl Into<SharedString>) -> Self {
        self.serial_font = Some(family.into());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Fired the moment the seal tears free and the button becomes live.
    pub fn on_seal_break(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_seal_break = Some(Rc::new(handler));
        self
    }

    /// Fired only once the seal is broken. Clicks on a sealed button never reach it.
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

const HEIGHT: f32 = 48.0;
const MIN_WIDTH: f32 = 256.0;
const PADDING_X: f32 = 20.0;
const RADIUS: f32 = 13.5;
/// Inset of the seal from the button edge.
const INSET: f32 = 3.0;
/// The seal's artwork is drawn for a 32px-tall seal and scaled to the real one:
/// shapes by `k`, type by `√k`.
const DESIGN_HEIGHT: f32 = 32.0;
const ICON: f32 = 17.0;
const GAP: f32 = 10.0;
const LABEL_SIZE: f32 = 15.0;
/// Corner poses, relative to the seal's top-right corner, in design units.
const REST: V2 = (-8.0, 7.0);
/// Pointer anywhere over the button (or keyboard focus): an invitation.
const PEEK: V2 = (-10.0, 8.5);
/// Pointer over the dog-ear itself.
const HOVER: V2 = (-13.0, 11.0);
/// The fingers pinch the corner up before the pull (anticipation).
const PINCH: V2 = (-15.0, 13.0);
/// A plain click on the seal tugs the corner to show where to grab.
const TUG: V2 = (-17.0, 15.0);
/// The corner a fresh seal's thumb never quite reached.
const FLICK: V2 = (-16.0, 14.0);
/// The grab handle: a 44px square hanging 8px past the top-right corner.
const TAB: f32 = 44.0;
const TAB_OVERHANG: f32 = 8.0;
/// How far the padlock's shackle rises when fully open, in icon units.
const SHACKLE_RISE: f32 = 3.4;
/// A fresh seal goes on over 760ms: the left edge touches down at 36%, and it
/// is smoothed flat to the right edge by 74%.
const RESEAL: f32 = 0.76;
const CONTACT: f32 = 0.36;
const FLAT: f32 = 0.74;
/// Degrees the hover light turns towards the pointer.
const LIGHT_TILT: f32 = 6.0;
/// Height (in px, rounded to device pixels) of the strips that clip printed
/// artwork to the stuck-down label.
const STRIP: f32 = 2.0;

const NORMAL: SpringConfig = SpringConfig::new(520.0, 17.0);
/// For paper that has just been let go: it overshoots and flutters.
const BOUNCY: SpringConfig = SpringConfig::new(640.0, 12.0);
const TILT: SpringConfig = SpringConfig::new(120.0, 20.0);

const L: Easing = Easing::Linear;
const EIO: Easing = Easing::EASE_IN_OUT;
const EASE_IN: Easing = Easing::CubicBezier(0.42, 0.0, 1.0, 1.0);
/// The shared ease-out for everything that settles.
const SETTLE: Easing = Easing::CubicBezier(0.22, 1.0, 0.36, 1.0);
/// Release overshoots into a stretch before settling: a jelly follow-through.
const JELLY: Easing = Easing::CubicBezier(0.3, 1.9, 0.45, 1.0);
const LID: Easing = Easing::CubicBezier(0.34, 1.56, 0.64, 1.0);
const SWEEP: Easing = Easing::CubicBezier(0.45, 0.0, 0.2, 1.0);
const POP: Easing = Easing::CubicBezier(0.2, 0.7, 0.3, 1.0);

/*
 * The padlock and dustbin paths below come from the free Pikaicons set
 * (https://pikaicons.com, @pikaicons/core-free), MIT License,
 * Copyright (c) 2026 Pikaicons.
 */

/// lock-close (duotone): the body, filled at 28%.
const LOCK_BODY: &str = "M4.143 15.498c-.154-2.001-.232-3.002.02-3.795.338-1.059 1.071-1.916 2.022-2.366q.117-.056.242-.098C7.113 9 8.035 9 9.697 9h4.606c1.662 0 2.584 0 3.27.239q.126.043.242.098c.951.45 1.684 1.307 2.021 2.366.253.793.176 1.794.02 3.795-.133 1.723-.2 2.584-.507 3.26-.41.901-1.119 1.604-1.987 1.969-.65.273-1.454.273-3.06.273H9.698c-1.605 0-2.408 0-3.06-.273-.867-.365-1.577-1.068-1.986-1.969-.308-.676-.374-1.537-.508-3.26Z";
/// lock-close: the body outline and keyhole.
const LOCK_LINES: &str = "M12 17v-2m0 0c.513 0 .929-.448.929-1s-.416-1-.929-1-.929.448-.929 1 .416 1 .929 1ZM17.573 9.239C16.887 9 15.965 9 14.303 9H9.697c-1.662 0-2.584 0-3.27.239m11.146 0q.126.043.242.098c.951.45 1.684 1.307 2.021 2.366.253.793.176 1.794.02 3.795-.133 1.723-.2 2.584-.507 3.26-.41.901-1.119 1.604-1.987 1.969-.65.273-1.454.273-3.06.273H9.698c-1.605 0-2.408 0-3.06-.273-.867-.365-1.577-1.068-1.986-1.969-.308-.676-.374-1.537-.508-3.26-.154-2.001-.232-3.002.02-3.795.338-1.059 1.071-1.916 2.022-2.366q.117-.056.242-.098";
/// delete-dustbin-01 (duotone): the bin.
const BIN_BODY: &str = "M6 6h12v9c0 1.864 0 2.796-.305 3.53a4 4 0 0 1-2.164 2.165C14.796 21 13.864 21 12 21s-2.796 0-3.53-.305a4 4 0 0 1-2.166-2.164C6 17.796 6 16.864 6 15z";
/// delete-dustbin-01: the lid, hinged at its right end.
const BIN_LID: &str = "m16 6-1.106-2.211a3.236 3.236 0 0 0-5.788 0L8 6M4 6h16";

/// The padlock's shackle raised by `rise` icon units. The long right leg stays
/// seated in the body while the short left leg comes free.
fn shackle(rise: f32) -> String {
    format!(
        "M17.573 9.239V{}c0-3.314-2.495-6-5.573-6S6.427 {} 6.427 {}v.239",
        9.0 - rise,
        5.686 - rise,
        9.0 - rise
    )
}

// ---------------------------------------------------------------------------
// Geometry
// ---------------------------------------------------------------------------

type V2 = (f32, f32);

fn add(a: V2, b: V2) -> V2 {
    (a.0 + b.0, a.1 + b.1)
}
fn sub(a: V2, b: V2) -> V2 {
    (a.0 - b.0, a.1 - b.1)
}
fn mul(a: V2, s: f32) -> V2 {
    (a.0 * s, a.1 * s)
}
fn dot(a: V2, b: V2) -> f32 {
    a.0 * b.0 + a.1 * b.1
}
fn cross(a: V2, b: V2) -> f32 {
    a.0 * b.1 - a.1 * b.0
}
fn length(a: V2) -> f32 {
    a.0.hypot(a.1)
}
fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}
fn lerp2(a: V2, b: V2, t: f32) -> V2 {
    (lerp(a.0, b.0, t), lerp(a.1, b.1, t))
}
fn smoothstep(e0: f32, e1: f32, x: f32) -> f32 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
fn pt(p: V2) -> Point<Pixels> {
    point(px(p.0), px(p.1))
}

/// The corner can only be pulled inwards: left and down.
fn clamp_q(q: V2) -> V2 {
    (q.0.min(0.0), q.1.max(0.0))
}

/// Clips a polygon to the half-plane where `side(p) >= 0`, recording where it crosses the edge.
pub(crate) fn clip_polygon(
    points: &[V2],
    side: impl Fn(V2) -> f32,
    mut crossings: Option<&mut Vec<V2>>,
) -> Vec<V2> {
    let n = points.len();
    let mut out = Vec::with_capacity(n + 2);
    for i in 0..n {
        let a = points[i];
        let b = points[(i + 1) % n];
        let (sa, sb) = (side(a), side(b));
        if sa >= 0.0 {
            out.push(a);
        }
        if (sa >= 0.0) != (sb >= 0.0) {
            let hit = lerp2(a, b, sa / (sa - sb));
            out.push(hit);
            if let Some(c) = crossings.as_deref_mut() {
                c.push(hit);
            }
        }
    }
    out
}

/// The seal's outline as a polygon, each rounded corner traced in short segments.
fn rounded_rect(origin: V2, w: f32, h: f32, r: f32, steps: usize) -> Vec<V2> {
    let r = r.min(w / 2.0).min(h / 2.0).max(0.0);
    let pi = std::f32::consts::PI;
    let corners = [
        (r, r, pi),
        (w - r, r, pi * 1.5),
        (w - r, h - r, 0.0),
        (r, h - r, pi * 0.5),
    ];
    let mut points = Vec::with_capacity(4 * (steps + 1));
    for (cx, cy, from) in corners {
        for i in 0..=steps {
            let a = from + i as f32 / steps as f32 * (pi / 2.0);
            points.push((origin.0 + cx + a.cos() * r, origin.1 + cy + a.sin() * r));
        }
    }
    points
}

fn signed_area(points: &[V2]) -> f32 {
    let n = points.len();
    (0..n)
        .map(|i| cross(points[i], points[(i + 1) % n]))
        .sum::<f32>()
        / 2.0
}

fn centroid(points: &[V2]) -> V2 {
    let n = points.len().max(1) as f32;
    let s = points.iter().fold((0.0, 0.0), |acc, &p| add(acc, p));
    mul(s, 1.0 / n)
}

/// Clips segment `a`–`b` to a convex polygon, returning the kept parameter range.
fn clip_segment(a: V2, b: V2, poly: &[V2], orientation: f32) -> Option<(f32, f32)> {
    let n = poly.len();
    if n < 3 || orientation == 0.0 {
        return None;
    }
    let d = sub(b, a);
    let (mut t0, mut t1) = (0.0_f32, 1.0_f32);
    for i in 0..n {
        let p = poly[i];
        let e = sub(poly[(i + 1) % n], p);
        let num = orientation * cross(e, sub(a, p));
        let den = orientation * cross(e, d);
        if den.abs() < 1e-9 {
            if num < 0.0 {
                return None;
            }
            continue;
        }
        let t = -num / den;
        if den > 0.0 {
            t0 = t0.max(t);
        } else {
            t1 = t1.min(t);
        }
        if t0 > t1 {
            return None;
        }
    }
    Some((t0, t1))
}

/// Clips a polyline to a convex polygon, keeping connected runs joined.
fn clip_polyline(points: &[V2], closed: bool, poly: &[V2]) -> Vec<(Vec<V2>, bool)> {
    let mut runs: Vec<(Vec<V2>, bool)> = Vec::new();
    let n = points.len();
    if n < 2 || poly.len() < 3 {
        return runs;
    }
    let orientation = signed_area(poly).signum();
    let segments = if closed { n } else { n - 1 };
    let mut open = false;
    let mut all_inside = true;
    for i in 0..segments {
        let (a, b) = (points[i], points[(i + 1) % n]);
        match clip_segment(a, b, poly, orientation) {
            Some((t0, t1)) => {
                let (pa, pb) = (lerp2(a, b, t0), lerp2(a, b, t1));
                all_inside &= t0 <= 1e-4 && t1 >= 1.0 - 1e-4;
                match runs.last_mut() {
                    Some((run, _)) if open && t0 <= 1e-4 => run.push(pb),
                    _ => runs.push((vec![pa, pb], false)),
                }
                open = t1 >= 1.0 - 1e-4;
            }
            None => {
                all_inside = false;
                open = false;
            }
        }
    }
    if closed && all_inside && runs.len() == 1 {
        runs[0].0.pop();
        runs[0].1 = true;
    }
    runs
}

/// Splits `a`–`b` into dashes `on` long with `off` gaps.
fn dashes(a: V2, b: V2, on: f32, off: f32) -> Vec<Vec<V2>> {
    let total = length(sub(b, a));
    let mut out = Vec::new();
    if total <= 0.0 || on <= 0.0 {
        return out;
    }
    let mut s = 0.0;
    while s < total {
        let e = (s + on).min(total);
        out.push(vec![lerp2(a, b, s / total), lerp2(a, b, e / total)]);
        s += on + off.max(0.01);
    }
    out
}

/// The fold of a seal whose top-right corner is pulled to `q` (relative to that corner).
#[derive(Clone, Copy, Debug)]
struct Fold {
    /// Unit vector from the corner towards where it was pulled.
    u: V2,
    /// Midpoint between the corner and the pulled point, on the fold line.
    mid: V2,
    len: f32,
}

impl Fold {
    fn new(q: V2, w: f32) -> Option<Self> {
        let q = clamp_q(q);
        let len = length(q);
        (len >= 0.5).then(|| Self {
            u: (q.0 / len, q.1 / len),
            mid: (w + q.0 / 2.0, q.1 / 2.0),
            len,
        })
    }

    /// Positive on the stuck-down side of the fold, negative on the lifted side.
    fn side(&self, p: V2) -> f32 {
        dot(sub(p, self.mid), self.u)
    }

    /// Mirrors `p` across the fold line.
    fn reflect(&self, p: V2) -> V2 {
        sub(p, mul(self.u, 2.0 * self.side(p)))
    }
}

/// Share of the seal (0–1) lifted off the button with the corner pulled to `q`.
fn lifted_share(q: V2, w: f32, h: f32) -> f32 {
    let Some(fold) = Fold::new(q, w) else {
        return 0.0;
    };
    let rect = [(0.0, 0.0), (w, 0.0), (w, h), (0.0, h)];
    let lifted = clip_polygon(&rect, |p| -fold.side(p), None);
    (signed_area(&lifted).abs() / (w * h).max(1.0)).clamp(0.0, 1.0)
}

/// Flattens an SVG path into polylines (and whether each was closed).
pub(crate) fn svg_polylines(d: &str) -> Vec<(Vec<V2>, bool)> {
    let bytes = d.as_bytes();
    let mut i = 0;
    let mut out = Vec::new();
    let mut current: Vec<V2> = Vec::new();
    let (mut pos, mut start) = ((0.0, 0.0), (0.0, 0.0));
    let mut last_cubic: Option<V2> = None;
    let mut cmd = b'M';

    fn skip(bytes: &[u8], i: &mut usize) {
        while *i < bytes.len() && (bytes[*i].is_ascii_whitespace() || bytes[*i] == b',') {
            *i += 1;
        }
    }
    fn number(bytes: &[u8], i: &mut usize) -> Option<f32> {
        skip(bytes, i);
        let start = *i;
        if *i < bytes.len() && (bytes[*i] == b'-' || bytes[*i] == b'+') {
            *i += 1;
        }
        let mut dot = false;
        while *i < bytes.len() {
            match bytes[*i] {
                b'0'..=b'9' => *i += 1,
                b'.' if !dot => {
                    dot = true;
                    *i += 1;
                }
                _ => break,
            }
        }
        if *i < bytes.len() && (bytes[*i] == b'e' || bytes[*i] == b'E') {
            *i += 1;
            if *i < bytes.len() && (bytes[*i] == b'-' || bytes[*i] == b'+') {
                *i += 1;
            }
            while *i < bytes.len() && bytes[*i].is_ascii_digit() {
                *i += 1;
            }
        }
        std::str::from_utf8(&bytes[start..*i]).ok()?.parse().ok()
    }
    fn flag(bytes: &[u8], i: &mut usize) -> Option<bool> {
        skip(bytes, i);
        let f = match bytes.get(*i)? {
            b'0' => false,
            b'1' => true,
            _ => return None,
        };
        *i += 1;
        Some(f)
    }
    fn pair(bytes: &[u8], i: &mut usize) -> Option<V2> {
        Some((number(bytes, i)?, number(bytes, i)?))
    }

    loop {
        skip(bytes, &mut i);
        if i >= bytes.len() {
            break;
        }
        let c = bytes[i];
        if c.is_ascii_alphabetic() {
            cmd = c;
            i += 1;
            if cmd == b'Z' || cmd == b'z' {
                if current.len() > 1 {
                    out.push((std::mem::take(&mut current), true));
                }
                current.clear();
                pos = start;
                last_cubic = None;
                continue;
            }
        }
        let rel = cmd.is_ascii_lowercase();
        let base = if rel { pos } else { (0.0, 0.0) };
        let before = i;
        let mut cubic = None;
        let ok = (|| -> Option<()> {
            match cmd.to_ascii_uppercase() {
                b'M' => {
                    let p = add(base, pair(bytes, &mut i)?);
                    if current.len() > 1 {
                        out.push((std::mem::take(&mut current), false));
                    }
                    current = vec![p];
                    pos = p;
                    start = p;
                    cmd = if rel { b'l' } else { b'L' };
                }
                b'L' => {
                    pos = add(base, pair(bytes, &mut i)?);
                    current.push(pos);
                }
                b'H' => {
                    let x = number(bytes, &mut i)?;
                    pos = (if rel { pos.0 + x } else { x }, pos.1);
                    current.push(pos);
                }
                b'V' => {
                    let y = number(bytes, &mut i)?;
                    pos = (pos.0, if rel { pos.1 + y } else { y });
                    current.push(pos);
                }
                b'C' | b'S' => {
                    let c1 = if cmd.eq_ignore_ascii_case(&b'C') {
                        add(base, pair(bytes, &mut i)?)
                    } else {
                        last_cubic.map_or(pos, |c| sub(mul(pos, 2.0), c))
                    };
                    let c2 = add(base, pair(bytes, &mut i)?);
                    let p = add(base, pair(bytes, &mut i)?);
                    let p0 = pos;
                    for s in 1..=8 {
                        let t = s as f32 / 8.0;
                        let u = 1.0 - t;
                        current.push(add(
                            add(mul(p0, u * u * u), mul(c1, 3.0 * u * u * t)),
                            add(mul(c2, 3.0 * u * t * t), mul(p, t * t * t)),
                        ));
                    }
                    pos = p;
                    cubic = Some(c2);
                }
                b'Q' => {
                    let c = add(base, pair(bytes, &mut i)?);
                    let p = add(base, pair(bytes, &mut i)?);
                    let p0 = pos;
                    for s in 1..=6 {
                        let t = s as f32 / 6.0;
                        let u = 1.0 - t;
                        current.push(add(add(mul(p0, u * u), mul(c, 2.0 * u * t)), mul(p, t * t)));
                    }
                    pos = p;
                }
                b'A' => {
                    let r = pair(bytes, &mut i)?;
                    let rotation = number(bytes, &mut i)?;
                    let large = flag(bytes, &mut i)?;
                    let sweep = flag(bytes, &mut i)?;
                    let p = add(base, pair(bytes, &mut i)?);
                    current.extend(arc_points(pos, r, rotation, large, sweep, p));
                    pos = p;
                }
                _ => return None,
            }
            Some(())
        })();
        last_cubic = cubic;
        if ok.is_none() && i == before {
            // Not a number where one was expected: skip the stray byte.
            i += 1;
        }
        if current.is_empty() {
            current.push(pos);
        }
    }
    if current.len() > 1 {
        out.push((current, false));
    }
    out
}

/// Points along an SVG elliptical arc (endpoint parameterisation), excluding `p0`.
fn arc_points(p0: V2, r: V2, rotation: f32, large: bool, sweep: bool, p1: V2) -> Vec<V2> {
    let (mut rx, mut ry) = (r.0.abs(), r.1.abs());
    if rx < 1e-6 || ry < 1e-6 || p0 == p1 {
        return vec![p1];
    }
    let (sin, cos) = rotation.to_radians().sin_cos();
    let (dx, dy) = ((p0.0 - p1.0) / 2.0, (p0.1 - p1.1) / 2.0);
    let (x1, y1) = (cos * dx + sin * dy, -sin * dx + cos * dy);
    let lambda = x1 * x1 / (rx * rx) + y1 * y1 / (ry * ry);
    if lambda > 1.0 {
        rx *= lambda.sqrt();
        ry *= lambda.sqrt();
    }
    let num = rx * rx * ry * ry - rx * rx * y1 * y1 - ry * ry * x1 * x1;
    let den = rx * rx * y1 * y1 + ry * ry * x1 * x1;
    let sign = if large == sweep { -1.0 } else { 1.0 };
    let coef = sign * (num / den).max(0.0).sqrt();
    let (cxp, cyp) = (coef * rx * y1 / ry, -coef * ry * x1 / rx);
    let c = (
        cos * cxp - sin * cyp + (p0.0 + p1.0) / 2.0,
        sin * cxp + cos * cyp + (p0.1 + p1.1) / 2.0,
    );
    let angle = |u: V2, v: V2| cross(u, v).atan2(dot(u, v));
    let u = ((x1 - cxp) / rx, (y1 - cyp) / ry);
    let v = ((-x1 - cxp) / rx, (-y1 - cyp) / ry);
    let theta = angle((1.0, 0.0), u);
    let mut delta = angle(u, v);
    let tau = std::f32::consts::TAU;
    if !sweep && delta > 0.0 {
        delta -= tau;
    } else if sweep && delta < 0.0 {
        delta += tau;
    }
    let steps = ((delta.abs() / (std::f32::consts::PI / 8.0)).ceil() as usize).max(2);
    (1..=steps)
        .map(|s| {
            let t = theta + delta * s as f32 / steps as f32;
            let (st, ct) = t.sin_cos();
            (
                c.0 + rx * ct * cos - ry * st * sin,
                c.1 + rx * ct * sin + ry * st * cos,
            )
        })
        .collect()
}

// ---------------------------------------------------------------------------
// Motion
// ---------------------------------------------------------------------------

fn since(now: Instant, then: Instant) -> f32 {
    now.saturating_duration_since(then).as_secs_f32()
}

/// Samples keyframes `(offset, values, easing)`; each frame's easing runs to the next frame.
fn kf<const N: usize>(t: f32, frames: &[(f32, [f32; N], Easing)]) -> [f32; N] {
    let t = t.clamp(0.0, 1.0);
    for pair in frames.windows(2) {
        let (a, b) = (&pair[0], &pair[1]);
        if t <= b.0 {
            let e = a.2.apply((t - a.0) / (b.0 - a.0).max(f32::EPSILON));
            return std::array::from_fn(|i| lerp(a.1[i], b.1[i], e));
        }
    }
    frames[frames.len() - 1].1
}

#[derive(Clone, Copy, Debug)]
enum Driver {
    Timed {
        start: Instant,
        duration: f32,
        easing: Easing,
    },
    Spring(Spring),
}

fn timed(duration: f32, easing: Easing) -> Driver {
    Driver::Timed {
        start: Instant::now(),
        duration,
        easing,
    }
}

fn spring(config: SpringConfig) -> Driver {
    let mut s = Spring::new(0.0, config);
    s.set_target(1.0);
    Driver::Spring(s)
}

/// What happens once a corner tween lands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Then {
    Stay,
    /// Settle back to the resting pose with a flutter.
    Settle,
}

/// Moves the corner as distance and angle around the seal's corner. A springy
/// tween may overshoot the distance (the paper slaps down past rest and
/// flutters back up), but the angle eases straight to its target, so the
/// corner never swings past the seal's edge.
#[derive(Clone, Copy, Debug)]
struct Tween {
    from_len: f32,
    from_angle: f32,
    to_len: f32,
    turn: f32,
    driver: Driver,
    arrived: bool,
    then: Then,
}

impl Tween {
    fn new(from: V2, to: V2, driver: Driver, then: Then) -> Self {
        let from_len = length(from);
        let to_len = length(to);
        let to_angle = to.1.atan2(to.0);
        // A flat corner has no direction of its own: it lifts along the target's.
        let from_angle = if from_len > 0.5 {
            from.1.atan2(from.0)
        } else {
            to_angle
        };
        let pi = std::f32::consts::PI;
        let mut turn = to_angle - from_angle;
        if turn > pi {
            turn -= 2.0 * pi;
        }
        if turn < -pi {
            turn += 2.0 * pi;
        }
        Self {
            from_len,
            from_angle,
            to_len,
            turn,
            driver,
            arrived: false,
            then,
        }
    }

    /// The corner now, and whether the tween has finished.
    fn sample(&mut self, now: Instant) -> (V2, bool) {
        let (t, done) = match &mut self.driver {
            Driver::Timed {
                start,
                duration,
                easing,
            } => {
                let p = if *duration <= 0.0 {
                    1.0
                } else {
                    since(now, *start) / *duration
                };
                (easing.apply(p), p >= 1.0)
            }
            Driver::Spring(s) => {
                let v = s.value(now);
                (v, s.is_settled())
            }
        };
        if t >= 1.0 {
            self.arrived = true;
        }
        // Once arrived, every bounce is a flutter sized by where it rests, not by
        // how far it travelled; pressing flatter than rest is held to a sliver.
        let travel = (self.to_len - self.from_len).clamp(-self.to_len * 0.5, self.to_len * 0.5);
        let swing = travel * (t - 1.0);
        let limit = if swing < 0.0 {
            (self.to_len * 0.15).max(0.75)
        } else {
            (self.to_len * 0.35).max(1.5)
        };
        let len = if self.arrived {
            self.to_len + limit * (swing / limit).tanh()
        } else {
            lerp(self.from_len, self.to_len, t)
        }
        .max(0.0);
        let angle = self.from_angle + self.turn * t.clamp(0.0, 1.0);
        ((angle.cos() * len, angle.sin() * len), done)
    }
}

/// The peeling corner's spring, chasing where the hand wants it.
#[derive(Clone, Copy, Debug)]
struct Follow {
    pos: V2,
    vel: V2,
    target: V2,
    /// How far the adhesive has let go so far (distance of the corner from rest).
    held: f32,
    /// How much more pull the glue holds before it next lets go; uneven, like real adhesive.
    grip: f32,
    active: bool,
    last: Option<Instant>,
}

/// While the seal is pulled the adhesive drags the button towards the hand.
#[derive(Clone, Copy, Debug)]
enum TensionAnim {
    /// The last of the adhesive holds on before the rip (anticipation); holds at the peak.
    Build { from: V2, peak: V2, start: Instant },
    /// Let go: the button swings past centre and back (follow-through).
    Release {
        from: V2,
        strength: f32,
        start: Instant,
    },
}

impl TensionAnim {
    fn value(&self, now: Instant) -> V2 {
        match *self {
            Self::Build { from, peak, start } => {
                let e = Easing::CubicBezier(0.5, 0.0, 0.9, 0.5).apply(since(now, start) / 0.3);
                lerp2(from, peak, e)
            }
            Self::Release {
                from,
                strength: s,
                start,
            } => {
                let [f] = kf(
                    since(now, start) / 0.56,
                    &[
                        (0.0, [1.0], Easing::CubicBezier(0.3, 0.0, 0.2, 1.0)),
                        (0.32, [-0.5 * s], EIO),
                        (0.64, [0.2 * s], EIO),
                        (0.84, [-0.06 * s], EIO),
                        (1.0, [0.0], L),
                    ],
                );
                mul(from, f)
            }
        }
    }

    fn settled(&self, now: Instant) -> bool {
        match *self {
            Self::Build { start, .. } => since(now, start) >= 0.3,
            Self::Release { start, .. } => since(now, start) >= 0.56,
        }
    }
}

/// Keyframed scale of the whole button, around a point low down (50% 80%).
#[derive(Clone, Copy, Debug)]
enum ScaleAnim {
    /// Volume-preserving squash: flat and wide, then it rebounds tall and settles.
    Squash {
        start: Instant,
        delay: f32,
        duration: f32,
        amount: f32,
    },
    /// A fresh seal pressed on: the button gives as the edge lands, more as the
    /// thumb smooths it flat, then springs back up.
    Press { start: Instant },
}

impl ScaleAnim {
    fn value(&self, now: Instant) -> Option<V2> {
        match *self {
            Self::Squash {
                start,
                delay,
                duration,
                amount: a,
            } => {
                let t = (since(now, start) - delay) / duration;
                (0.0..=1.0).contains(&t).then(|| {
                    let ease = Easing::CubicBezier(0.3, 0.0, 0.3, 1.0);
                    let [x, y] = kf(
                        t,
                        &[
                            (0.0, [1.0, 1.0], ease),
                            (0.3, [1.0 + a * 0.45, 1.0 - a], ease),
                            (0.62, [1.0 - a * 0.15, 1.0 + a * 0.35], EIO),
                            (1.0, [1.0, 1.0], L),
                        ],
                    );
                    (x, y)
                })
            }
            Self::Press { start } => {
                let press_start = RESEAL * CONTACT - 0.02;
                let at = |time: f32| (time - press_start) / 0.56;
                let t = (since(now, start) - press_start) / 0.56;
                (0.0..=1.0).contains(&t).then(|| {
                    let [x, y] = kf(
                        t,
                        &[
                            (0.0, [1.0, 1.0], Easing::CubicBezier(0.3, 0.0, 0.3, 1.0)),
                            (at(press_start + 0.07), [1.012, 0.972], EIO),
                            (
                                at(RESEAL * FLAT - 0.09),
                                [1.004, 0.992],
                                Easing::CubicBezier(0.4, 0.0, 0.6, 1.0),
                            ),
                            (
                                at(RESEAL * FLAT + 0.01),
                                [1.02, 0.955],
                                Easing::CubicBezier(0.3, 0.0, 0.3, 1.0),
                            ),
                            (at(RESEAL * FLAT + 0.15), [0.994, 1.016], EIO),
                            (1.0, [1.0, 1.0], L),
                        ],
                    );
                    (x, y)
                })
            }
        }
    }

    fn finished(&self, now: Instant) -> bool {
        match *self {
            Self::Squash {
                start,
                delay,
                duration,
                ..
            } => since(now, start) > delay + duration,
            Self::Press { start } => since(now, start) > RESEAL * CONTACT - 0.02 + 0.56,
        }
    }
}

/// A one-off band of light across the foil.
#[derive(Clone, Copy, Debug)]
struct Sweep {
    start: Instant,
    delay: f32,
    duration: f32,
    easing: Easing,
}

impl Sweep {
    /// Eased progress while the sweep is crossing.
    fn sample(&self, now: Instant) -> Option<f32> {
        let t = (since(now, self.start) - self.delay) / self.duration;
        (0.0..=1.0).contains(&t).then(|| self.easing.apply(t))
    }

    fn finished(&self, now: Instant) -> bool {
        since(now, self.start) > self.delay + self.duration
    }
}

/// The torn seal tumbling away in an arc, spinning about the point the hand held.
#[derive(Clone, Copy, Debug)]
struct Flight {
    start: Instant,
    dir_x: f32,
    spin: f32,
    pivot: V2,
}

/// A transform applied to the whole seal (its flight, or a fresh seal being
/// pressed on), as CSS `perspective() translate() scale() rotate() rotateY() rotateX()`
/// around `pivot`.
#[derive(Clone, Copy, Debug)]
struct Overlay {
    pivot: V2,
    tx: f32,
    ty: f32,
    scale: f32,
    rot: f32,
    turn_y: f32,
    turn_x: f32,
    persp: f32,
}

impl Overlay {
    const IDENTITY: Self = Self {
        pivot: (0.0, 0.0),
        tx: 0.0,
        ty: 0.0,
        scale: 1.0,
        rot: 0.0,
        turn_y: 0.0,
        turn_x: 0.0,
        persp: 0.0,
    };

    fn apply(&self, p: V2) -> V2 {
        let (mut x, mut y) = sub(p, self.pivot);
        let mut z = 0.0;
        if self.turn_x != 0.0 {
            let (s, c) = self.turn_x.sin_cos();
            z = y * s;
            y *= c;
        }
        if self.turn_y != 0.0 {
            let (s, c) = self.turn_y.sin_cos();
            let nx = x * c + z * s;
            z = -x * s + z * c;
            x = nx;
        }
        if self.rot != 0.0 {
            let (s, c) = self.rot.sin_cos();
            (x, y) = (x * c - y * s, x * s + y * c);
        }
        x = x * self.scale + self.tx;
        y = y * self.scale + self.ty;
        if self.persp > 0.0 {
            let w = (1.0 - z / self.persp).max(0.05);
            x /= w;
            y /= w;
        }
        add((x, y), self.pivot)
    }
}

// ---------------------------------------------------------------------------
// State
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase {
    Sealed,
    Peeling,
    Tearing,
    Armed,
    Fired,
}

#[derive(Clone, Copy, Debug)]
struct Drag {
    start: Point<Pixels>,
    from: V2,
}

struct SealState {
    phase: Phase,
    serial: u32,
    /// The corner's offset from the seal's top-right corner, in px.
    q: V2,
    tween: Option<Tween>,
    follow: Follow,
    /// How hard the adhesive holds at the peel line, 0–1: (target, shown).
    glue: (f32, f32),
    /// The corner's smoothed speed: (sampled at, at position, 0 still – 1 a fast pull).
    speed: (Instant, V2, f32),
    drag: Option<Drag>,
    /// The click that follows a peel is not an activation.
    suppress_click: bool,
    hovered: bool,
    over_tab: bool,
    /// Keyboard focus lifts the corner like a hover.
    focus_lift: bool,
    focus_visible: bool,
    pressed: bool,
    press_live: bool,
    tension: V2,
    tension_anim: Option<TensionAnim>,
    shudders: Vec<(Instant, f32, f32)>,
    last_shudder: Option<Instant>,
    scale_anim: Option<ScaleAnim>,
    press: Transition,
    content: Transition,
    hover: Transition,
    lid: Transition,
    red: Transition,
    tilt: Spring,
    tilt_snap: bool,
    glare: Option<Sweep>,
    live_glare: Option<Instant>,
    flight: Option<Flight>,
    reseal: Option<Instant>,
    flick_at: Option<Instant>,
    wake: Option<Instant>,
    fire_anim: Option<Instant>,
    task: Option<Task<()>>,
    bounds: Rc<Cell<Option<Bounds<Pixels>>>>,
    focus: FocusHandle,
    rng: u32,
    // Latest props.
    disabled: bool,
    tear_threshold: f32,
    reseal_after: Duration,
    on_seal_break: Option<BreakHandler>,
    on_click: Option<ClickHandler>,
}

impl SealState {
    fn new(serial: u32, focus: FocusHandle) -> Self {
        let now = Instant::now();
        let k = (HEIGHT - INSET * 2.0) / DESIGN_HEIGHT;
        Self {
            phase: Phase::Sealed,
            serial,
            q: mul(REST, k),
            tween: None,
            follow: Follow {
                pos: (0.0, 0.0),
                vel: (0.0, 0.0),
                target: (0.0, 0.0),
                held: 0.0,
                grip: 1.0,
                active: false,
                last: None,
            },
            glue: (0.0, 0.0),
            speed: (now, mul(REST, k), 0.0),
            drag: None,
            suppress_click: false,
            hovered: false,
            over_tab: false,
            focus_lift: false,
            focus_visible: false,
            pressed: false,
            press_live: false,
            tension: (0.0, 0.0),
            tension_anim: None,
            shudders: Vec::new(),
            last_shudder: None,
            scale_anim: None,
            press: Transition::new(0.0),
            content: Transition::new(0.35),
            hover: Transition::new(0.0),
            lid: Transition::new(0.0),
            red: Transition::new(0.0),
            tilt: Spring::new(0.0, TILT),
            tilt_snap: false,
            glare: None,
            live_glare: None,
            flight: None,
            reseal: None,
            flick_at: None,
            wake: None,
            fire_anim: None,
            task: None,
            bounds: Rc::new(Cell::new(None)),
            focus,
            rng: 0x9e37_79b9,
            disabled: false,
            tear_threshold: 0.4,
            reseal_after: ms(1600),
            on_seal_break: None,
            on_click: None,
        }
    }

    fn seal_size(&self) -> V2 {
        self.bounds
            .get()
            .map_or((MIN_WIDTH - INSET * 2.0, HEIGHT - INSET * 2.0), |b| {
                (
                    (b.size.width.as_f32() - INSET * 2.0).max(1.0),
                    (b.size.height.as_f32() - INSET * 2.0).max(1.0),
                )
            })
    }

    /// A corner pose, scaled to this seal.
    fn pose(&self, p: V2) -> V2 {
        mul(p, self.seal_size().1 / DESIGN_HEIGHT)
    }

    fn lifted(&self) -> f32 {
        let (w, h) = self.seal_size();
        lifted_share(self.q, w, h)
    }

    fn random(&mut self) -> f32 {
        let mut x = self.rng;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.rng = x;
        (x >> 8) as f32 / (1u32 << 24) as f32
    }

    /// Where the tab settles: lifted further over the tab, a little over the button, flat otherwise.
    fn rest_target(&self) -> V2 {
        self.pose(if self.over_tab {
            HOVER
        } else if self.hovered || self.focus_lift {
            PEEK
        } else {
            REST
        })
    }

    fn tween_to(&mut self, target: V2, driver: Driver, then: Then) {
        self.tween = Some(Tween::new(self.q, target, driver, then));
    }

    fn spring_to(&mut self, target: V2, bouncy: bool) {
        self.tween_to(
            target,
            spring(if bouncy { BOUNCY } else { NORMAL }),
            Then::Stay,
        );
    }

    fn squash(&mut self, amount: f32, delay: f32, duration: f32) {
        self.scale_anim = Some(ScaleAnim::Squash {
            start: Instant::now(),
            delay,
            duration,
            amount,
        });
    }

    fn current_tension(&self, now: Instant) -> V2 {
        self.tension_anim.map_or(self.tension, |a| a.value(now))
    }

    /// Lets the tension go: the button swings past centre and back.
    fn release_tension(&mut self, strength: f32) {
        let from = self.current_tension(Instant::now());
        self.tension = (0.0, 0.0);
        self.tension_anim = (length(from) >= 0.05).then(|| TensionAnim::Release {
            from,
            strength,
            start: Instant::now(),
        });
    }

    /// Each time the adhesive lets go it gives with a tiny shudder through the button.
    fn shudder(&mut self, strength: f32) {
        let now = Instant::now();
        if self.last_shudder.is_some_and(|t| since(now, t) < 0.055) {
            return;
        }
        self.last_shudder = Some(now);
        self.shudders
            .push((now, 0.35 + 0.45 * strength, 0.25 + 0.3 * strength));
    }

    /// The glare: one soft band of light shimmering across the foil while the
    /// hologram turns with it. A shimmer already running is left to finish.
    fn sweep_glare(&mut self, delay: f32, duration: f32, easing: Easing) {
        let now = Instant::now();
        if self.glare.is_some_and(|g| !g.finished(now)) {
            return;
        }
        self.glare = Some(Sweep {
            start: now,
            delay,
            duration,
            easing,
        });
    }

    fn set_hovered(&mut self, hovered: bool) {
        self.hovered = hovered;
        if hovered {
            self.tilt_snap = true;
            if self.phase == Phase::Sealed && !self.disabled {
                let target = self.rest_target();
                self.spring_to(target, false);
                self.sweep_glare(0.0, 0.75, SWEEP);
            }
        } else {
            // The tab hangs past the button's edge and tracks its own hover, so
            // leaving the button doesn't clear it.
            self.tilt.set_target(0.0);
            if self.phase == Phase::Sealed {
                let target = self.rest_target();
                self.spring_to(target, false);
            }
        }
    }

    fn set_over_tab(&mut self, over: bool) {
        self.over_tab = over;
        if self.phase == Phase::Sealed && !self.disabled {
            let target = self.rest_target();
            self.spring_to(target, false);
        }
    }

    /// A tug at the corner, as if flicked: it springs past the hover lift and flutters back.
    fn tug(&mut self) {
        let target = self.pose(TUG);
        self.tween_to(target, timed(0.13, Easing::EASE_OUT), Then::Settle);
    }

    /// Grabs the dog-ear. Anticipation: the fingers pinch the corner up a touch
    /// before the pull, and the button gives a little under the grip.
    fn start_peel(&mut self, pointer: Point<Pixels>) -> bool {
        if self.phase != Phase::Sealed || self.disabled {
            return false;
        }
        self.flick_at = None;
        self.glare = None;
        let pinch = self.pose(PINCH);
        self.tween_to(pinch, timed(0.09, Easing::EASE_OUT), Then::Stay);
        self.squash(0.025, 0.0, 0.22);
        self.drag = Some(Drag {
            start: pointer,
            from: pinch,
        });
        self.glue = (0.0, 0.0);
        self.follow.held = length(pinch);
        self.follow.pos = self.q;
        self.follow.target = pinch;
        self.follow.vel = (0.0, 0.0);
        self.follow.active = false;
        self.phase = Phase::Peeling;
        self.suppress_click = true;
        true
    }

    fn drag_to(&mut self, pointer: Point<Pixels>) {
        let Some(drag) = self.drag.filter(|_| self.phase == Phase::Peeling) else {
            return;
        };
        let dx = (pointer.x - drag.start.x).as_f32();
        let dy = (pointer.y - drag.start.y).as_f32();
        // Where the hand wants the corner (it can only be pulled left and down).
        let want = ((drag.from.0 + dx).min(0.0), (drag.from.1 + dy).max(0.0));
        if self.tween.take().is_some() {
            // The hand takes over from the pinch, from wherever the corner is now.
            self.follow.pos = self.q;
        }
        if !self.follow.active {
            self.follow.active = true;
            self.follow.last = None;
        }
        // Catch and release: the adhesive holds the peel line while the paper
        // stretches a little towards the hand; once the pull builds past what the
        // glue can hold, it lets go in one step and the spring snaps after it.
        let k = self.seal_size().1 / DESIGN_HEIGHT;
        let want_len = length(want);
        let step = 6.0 * k * self.follow.grip;
        if want_len <= self.follow.held || want_len < 1.0 {
            self.follow.held = want_len;
            self.follow.target = want;
            self.glue.0 = 0.0;
        } else {
            let excess = want_len - self.follow.held;
            if excess > step {
                self.follow.held = want_len;
                self.follow.target = want;
                self.follow.grip = 0.65 + self.random() * 0.7;
                // The glue lets go: its strands snap at once.
                self.glue = (0.0, 0.0);
                self.shudder((excess / (step * 3.0)).min(1.0));
            } else {
                let reach = (self.follow.held + excess * 0.3) / want_len;
                self.follow.target = mul(want, reach);
                self.glue.0 = excess / step;
            }
        }
        // The pull on the corner drags the button towards the hand, more as more adhesive lets go.
        let grip = 0.5 + self.lifted();
        self.tension = (
            (dx * 0.035 * grip).clamp(-3.5, 3.5),
            (dy * 0.035 * grip).clamp(-3.0, 3.0),
        );
        self.tension_anim = None;
    }

    fn end_drag(&mut self, handle: AnyWindowHandle, cx: &mut Context<Self>) {
        if self.drag.take().is_none() {
            return;
        }
        self.glue = (0.0, 0.0);
        // Judge the release from where the hand let go, not where the trailing corner is.
        if self.follow.active {
            self.q = clamp_q(self.follow.target);
        }
        self.follow.active = false;
        if self.lifted() >= self.tear_threshold {
            self.tear_off(handle, cx);
        } else {
            self.lay_back();
        }
    }

    /// Let go too early: the seal slaps back down with a flutter, and the button
    /// swings back from the pull and takes the slap.
    fn lay_back(&mut self) {
        self.phase = Phase::Sealed;
        let target = self.rest_target();
        self.spring_to(target, true);
        self.release_tension(1.0);
        self.squash(0.035, 0.07, 0.34);
    }

    /// Escape mid-peel (or disabled mid-peel): the hand lets go, however far the label has come.
    fn cancel_peel(&mut self) {
        if self.phase != Phase::Peeling || self.drag.take().is_none() {
            return;
        }
        self.glue = (0.0, 0.0);
        self.follow.active = false;
        self.lay_back();
    }

    /// Tears the seal free: one last yank, then it flies off and the button wakes up.
    fn tear_off(&mut self, handle: AnyWindowHandle, cx: &mut Context<Self>) {
        if !matches!(self.phase, Phase::Sealed | Phase::Peeling) {
            return;
        }
        self.phase = Phase::Tearing;
        self.drag = None;
        self.follow.active = false;
        self.glue = (0.0, 0.0);
        self.flick_at = None;
        self.glare = None;
        let (w, h) = self.seal_size();
        let q = self.q;
        let pulled = length(q);
        let dir = if pulled > 4.0 {
            mul(q, 1.0 / pulled)
        } else {
            (-0.82, 0.57)
        };
        // The rest of the adhesive lets go at once: the seal leaves as a half-folded sheet.
        let reach = 0.0_f32
            .max(-w * dir.0)
            .max(h * dir.1)
            .max(-w * dir.0 + h * dir.1);
        let pull_to = (pulled * 1.15).max(reach * 1.05);
        self.tween_to(
            mul(dir, pull_to),
            timed(0.32, Easing::CubicBezier(0.5, 0.0, 0.8, 0.4)),
            Then::Stay,
        );
        // Anticipation: tension builds for a moment before it rips.
        let now = Instant::now();
        let held = self.current_tension(now);
        let from = if length(held) > 0.05 {
            held
        } else {
            mul(dir, 1.2)
        };
        self.tension = (0.0, 0.0);
        self.tension_anim = Some(TensionAnim::Build {
            from,
            peak: mul(from, 1.6),
            start: now,
        });
        let dir_x = dir.0;
        self.task = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(ms(320)).await;
            if this
                .update(cx, |s, cx| {
                    s.rip(dir_x);
                    cx.notify();
                })
                .is_err()
            {
                return;
            }
            // Overlapping action: the button comes alive while the seal is still in the air.
            cx.background_executor().timer(ms(160)).await;
            let Ok(handler) = this.update(cx, |s, cx| {
                cx.notify();
                s.finish()
            }) else {
                return;
            };
            if let Some(handler) = handler {
                cx.update_window(handle, |_, window, cx| handler(window, cx))
                    .ok();
            }
        }));
    }

    /// Rip: the button recoils past centre and wobbles, and the seal flies off.
    fn rip(&mut self, dir_x: f32) {
        if self.phase != Phase::Tearing {
            return;
        }
        self.release_tension(1.4);
        self.squash(0.05, 0.0, 0.42);
        let w = self.seal_size().0;
        self.flight = Some(Flight {
            start: Instant::now(),
            dir_x,
            spin: if dir_x < 0.0 { -1.0 } else { 1.0 },
            pivot: (w + self.q.0, self.q.1),
        });
    }

    fn finish(&mut self) -> Option<BreakHandler> {
        if self.phase != Phase::Tearing {
            return None;
        }
        self.phase = Phase::Armed;
        let now = Instant::now();
        self.wake = Some(now);
        self.live_glare = Some(now);
        self.on_seal_break.clone()
    }

    /// Fires the action. Returns the click handler to call.
    fn fire(&mut self, cx: &mut Context<Self>) -> Option<ClickHandler> {
        self.fire_anim = Some(Instant::now());
        if !self.reseal_after.is_zero() {
            self.phase = Phase::Fired;
            let after = self.reseal_after;
            self.task = Some(cx.spawn(async move |this, cx| {
                cx.background_executor().timer(after).await;
                this.update(cx, |s, cx| {
                    s.reseal();
                    cx.notify();
                })
                .ok();
            }));
        }
        self.on_click.clone()
    }

    /// Presses a fresh seal on, the way a hand applies one.
    fn reseal(&mut self) {
        if self.phase != Phase::Fired {
            return;
        }
        self.serial = self.serial.wrapping_add(1);
        self.phase = Phase::Sealed;
        // Laid flat while it comes down; the dog-ear only lifts once it is pressed on.
        self.q = (0.0, 0.0);
        self.tween = None;
        self.flight = None;
        let now = Instant::now();
        self.reseal = Some(now);
        self.flick_at = Some(now + Duration::from_secs_f32(RESEAL * FLAT + 0.02));
        self.scale_anim = Some(ScaleAnim::Press { start: now });
        // A band of light runs ahead of the thumb as it smooths the seal down.
        self.glare = Some(Sweep {
            start: now,
            delay: RESEAL * CONTACT - 0.03,
            duration: RESEAL * (FLAT - CONTACT) + 0.13,
            easing: Easing::CubicBezier(0.35, 0.0, 0.3, 1.0),
        });
    }

    fn follow_settled(&self) -> bool {
        length(sub(self.follow.target, self.follow.pos)) < 0.05
            && length(self.follow.vel) < 0.5
            && (self.glue.0 - self.glue.1).abs() < 0.01
    }

    fn advance(&mut self, now: Instant, handle: AnyWindowHandle, cx: &mut Context<Self>) {
        let (w, h) = self.seal_size();
        if self.phase == Phase::Peeling && self.follow.active && self.tween.is_none() {
            // The corner has weight: a stiff, slightly underdamped spring after the hand.
            let dt = self
                .follow
                .last
                .map_or(1.0 / 60.0, |last| since(now, last).clamp(0.001, 0.032));
            self.follow.last = Some(now);
            let mut remaining = dt;
            while remaining > 0.0 {
                let step = remaining.min(1.0 / 240.0);
                let f = &mut self.follow;
                let accel = sub(mul(sub(f.target, f.pos), 720.0), mul(f.vel, 34.0));
                f.vel = add(f.vel, mul(accel, step));
                f.pos = add(f.pos, mul(f.vel, step));
                remaining -= step;
            }
            // The strands stretch out over a few frames as the strain builds.
            self.glue.1 += (self.glue.0 - self.glue.1) * (dt * 16.0).min(1.0);
            self.q = clamp_q(self.follow.pos);
            // Past most of the way, the adhesive gives up on its own.
            if lifted_share(self.q, w, h) > self.tear_threshold.max(0.75) {
                self.drag = None;
                self.tear_off(handle, cx);
            }
        } else if let Some(mut tween) = self.tween.take() {
            let (q, done) = tween.sample(now);
            self.q = clamp_q(q);
            if !done {
                self.tween = Some(tween);
            } else if tween.then == Then::Settle
                && self.phase == Phase::Sealed
                && self.drag.is_none()
            {
                let target = self.rest_target();
                self.spring_to(target, true);
            }
        }
        // The corner a fresh seal's thumb never reached springs up, flutters, and settles.
        if let Some(at) = self.flick_at
            && now >= at
        {
            self.flick_at = None;
            if self.phase == Phase::Sealed && self.drag.is_none() {
                let target = self.pose(FLICK);
                self.tween_to(target, timed(0.11, Easing::EASE_OUT), Then::Settle);
            }
        }
        // How fast the corner is travelling, eased so one jumpy frame doesn't flicker the fold.
        let elapsed = since(now, self.speed.0);
        if elapsed > 0.004 {
            let moved = length(sub(self.q, self.speed.1));
            let raw = (moved / elapsed / (500.0 * h / DESIGN_HEIGHT)).min(1.0);
            self.speed.2 = if elapsed > 0.1 {
                raw * 0.5
            } else {
                self.speed.2 + (raw - self.speed.2) * (elapsed * 14.0).min(1.0)
            };
            self.speed.0 = now;
            self.speed.1 = self.q;
        }

        self.shudders.retain(|&(t, ..)| since(now, t) < 0.12);
        if self
            .tension_anim
            .is_some_and(|a| matches!(a, TensionAnim::Release { .. }) && a.settled(now))
        {
            self.tension_anim = None;
        }
        if self.scale_anim.is_some_and(|a| a.finished(now)) {
            self.scale_anim = None;
        }
        if self.glare.is_some_and(|g| g.finished(now)) {
            self.glare = None;
        }
        let expire = |slot: &mut Option<Instant>, after: f32| {
            if slot.is_some_and(|t| since(now, t) > after) {
                *slot = None;
            }
        };
        expire(&mut self.live_glare, 0.22 + 0.76);
        expire(&mut self.wake, 0.54);
        expire(&mut self.fire_anim, 0.52);
        expire(&mut self.reseal, RESEAL + 0.24 + 0.13 + 0.42);
    }

    fn frame(
        &mut self,
        now: Instant,
        focus_visible: bool,
        seal_label: SharedString,
        serial_font: Option<SharedString>,
    ) -> Frame {
        let disabled = self.disabled;
        let live = self.phase == Phase::Armed && !disabled;
        self.content.animate_to(
            if self.phase == Phase::Armed {
                1.0
            } else {
                0.35
            },
            ms(300),
            SETTLE,
        );
        if live && self.hovered {
            self.hover.animate_to(1.0, ms(200), Easing::EASE_OUT);
        } else {
            self.hover.animate_to(0.0, ms(300), Easing::EASE_OUT);
        }
        let pressing = self.pressed && !disabled && (live || self.phase == Phase::Sealed);
        if pressing {
            self.press.animate_to(1.0, ms(100), Easing::EASE_OUT);
        } else {
            self.press.animate_to(0.0, ms(500), JELLY);
        }
        // The lid opens on hover and focus, and slams shut on press.
        let lit = live && (self.hovered || focus_visible);
        if lit && pressing {
            self.lid.animate_to(0.0, ms(75), EASE_IN);
        } else {
            self.lid
                .animate_to(if lit { 1.0 } else { 0.0 }, ms(200), LID);
        }
        self.red
            .animate_to(if lit { 1.0 } else { 0.0 }, ms(200), Easing::EASE_OUT);

        let p = self.press.value(now);
        let (kx, ky) = if self.press_live {
            (1.03, 0.9)
        } else {
            (1.012, 0.955)
        };
        let mut squash = (1.0 + (kx - 1.0) * p, 1.0 + (ky - 1.0) * p);
        if let Some(s) = self.scale_anim.and_then(|a| a.value(now)) {
            squash = (squash.0 * s.0, squash.1 * s.1);
        }
        let mut offset = self.current_tension(now);
        for &(start, a, b) in &self.shudders {
            let [x, y] = kf(
                since(now, start) / 0.12,
                &[
                    (0.0, [0.0, 0.0], L),
                    (0.2, [a, -b], L),
                    (0.5, [-b, b], L),
                    (0.78, [b / 2.0, 0.0], L),
                    (1.0, [0.0, 0.0], L),
                ],
            );
            offset = add(offset, (x, y));
        }

        let (_, h) = self.seal_size();
        let k = h / DESIGN_HEIGHT;
        let flight = self.flight.filter(|f| since(now, f.start) < 0.48);
        let resealing = self.reseal.filter(|r| since(now, *r) < RESEAL);
        let seal_shown = matches!(self.phase, Phase::Sealed | Phase::Peeling | Phase::Tearing)
            || flight.is_some();
        let (overlay, seal_opacity) = if let Some(f) = flight {
            let [tx, ty, rot, scale, opacity] = kf(
                since(now, f.start) / 0.48,
                &[
                    (
                        0.0,
                        [0.0, 0.0, 0.0, 1.0, 1.0],
                        Easing::CubicBezier(0.2, 0.7, 0.4, 1.0),
                    ),
                    (
                        0.3,
                        [f.dir_x * 24.0, -16.0, f.spin * 12.0, 1.02, 1.0],
                        Easing::CubicBezier(0.5, 0.0, 0.9, 0.6),
                    ),
                    (1.0, [f.dir_x * 64.0, 56.0, f.spin * 40.0, 0.86, 0.0], L),
                ],
            );
            let overlay = Overlay {
                pivot: f.pivot,
                tx,
                ty,
                scale,
                rot: rot.to_radians(),
                ..Overlay::IDENTITY
            };
            (overlay, opacity)
        } else if let Some(r) = resealing {
            // Held above the button, nearer and tipped towards the hand, it touches
            // down on its left edge and is smoothed flat towards the right.
            let t = since(now, r) / RESEAL;
            let [x, y, scale, turn_y, turn_x] = kf(
                t,
                &[
                    (
                        0.0,
                        [7.0, -6.0, 1.14, -30.0, 9.0],
                        Easing::CubicBezier(0.3, 0.0, 0.7, 0.6),
                    ),
                    (
                        CONTACT,
                        [0.0, 0.0, 1.0, -17.0, 0.0],
                        Easing::CubicBezier(0.35, 0.0, 0.45, 1.0),
                    ),
                    (
                        FLAT,
                        [0.0, 0.0, 1.0, 0.0, 0.0],
                        Easing::CubicBezier(0.3, 0.0, 0.4, 1.0),
                    ),
                    (0.84, [0.0, 0.0, 1.0, 1.1, 0.0], EIO),
                    (0.93, [0.0, 0.0, 1.0, -0.3, 0.0], EIO),
                    (1.0, [0.0, 0.0, 1.0, 0.0, 0.0], L),
                ],
            );
            let [opacity] = kf(
                t,
                &[
                    (0.0, [0.0], Easing::CubicBezier(0.3, 0.0, 0.7, 0.6)),
                    (0.16, [1.0], L),
                    (1.0, [1.0], L),
                ],
            );
            let overlay = Overlay {
                pivot: (0.0, h / 2.0),
                tx: x * k,
                ty: y * k,
                scale,
                rot: 0.0,
                turn_y: turn_y.to_radians(),
                turn_x: turn_x.to_radians(),
                persp: 600.0 * k,
            };
            (overlay, opacity)
        } else {
            (Overlay::IDENTITY, 1.0)
        };

        let glare = self.glare.and_then(|g| g.sample(now)).map(|e| {
            let [opacity] = kf(
                e,
                &[
                    (0.0, [0.0], L),
                    (0.15, [1.0], L),
                    (0.8, [1.0], L),
                    (1.0, [0.0], L),
                ],
            );
            (e, opacity, -60.0 + 120.0 * e)
        });
        // The serial rolls over to the next number once a fresh seal has settled.
        let serial_roll = self.reseal.map_or((0.0, 1.0), |r| {
            let t = (since(now, r) - (RESEAL * FLAT + 0.06)) / 0.34;
            if t < 0.0 {
                (5.0, 0.0)
            } else {
                let [y, o] = kf(
                    t,
                    &[
                        (0.0, [5.0, 0.0], POP),
                        (0.7, [-1.0, 1.0], EIO),
                        (1.0, [0.0, 1.0], L),
                    ],
                );
                (y, o)
            }
        });
        // And a final twinkle at the dog-ear.
        let glints = [0, 1].map(|i| {
            self.reseal.and_then(|r| {
                let delay = RESEAL + 0.24 + i as f32 * 0.13;
                let duration = if i == 0 { 0.52 } else { 0.42 };
                let t = (since(now, r) - delay) / duration;
                (0.0..=1.0).contains(&t).then(|| {
                    kf(
                        t,
                        &[
                            (
                                0.0,
                                [0.0, -45.0, 0.0],
                                Easing::CubicBezier(0.2, 0.8, 0.3, 1.0),
                            ),
                            (
                                0.4,
                                [1.15, 10.0, 1.0],
                                Easing::CubicBezier(0.5, 0.0, 0.8, 0.4),
                            ),
                            (1.0, [0.0, 45.0, 0.0], L),
                        ],
                    )
                })
            })
        });
        // The shadow a fresh seal casts as it comes down: soft and far off while it is
        // high, tightening and darkening as it nears, gone once it lies flat.
        let land = resealing.map(|r| {
            let t = since(now, r) / RESEAL;
            let [dx, dy, scale, blur] = kf(
                t,
                &[
                    (
                        0.0,
                        [12.0 * k, 14.0 * k, 1.08, 9.0],
                        Easing::CubicBezier(0.3, 0.0, 0.7, 0.6),
                    ),
                    (
                        CONTACT,
                        [3.0 * k, 3.0 * k, 1.0, 3.0],
                        Easing::CubicBezier(0.35, 0.0, 0.45, 1.0),
                    ),
                    (FLAT, [0.0, 0.5, 1.0, 1.0], Easing::EASE_OUT),
                    (1.0, [0.0, 0.0, 1.0, 1.0], L),
                ],
            );
            let [opacity] = kf(
                t,
                &[
                    (0.0, [0.0], Easing::CubicBezier(0.3, 0.0, 0.7, 0.6)),
                    (0.16, [0.18], L),
                    (CONTACT, [0.42], Easing::CubicBezier(0.35, 0.0, 0.45, 1.0)),
                    (FLAT, [0.12], Easing::EASE_OUT),
                    (1.0, [0.0], L),
                ],
            );
            [dx, dy, scale, blur, opacity]
        });
        // The same light sweeps once across the button the moment it comes alive.
        let live_glare = self.live_glare.and_then(|s| {
            let t = (since(now, s) - 0.22) / 0.76;
            (0.0..=1.0).contains(&t).then(|| {
                let e = SWEEP.apply(t);
                let [opacity] = kf(
                    e,
                    &[
                        (0.0, [0.0], L),
                        (0.15, [1.0], L),
                        (0.75, [1.0], L),
                        (1.0, [0.0], L),
                    ],
                );
                (-1.1 + 4.4 * e, opacity)
            })
        });
        // The bin pops awake with an overshoot and a twist; on fire it squashes, hops and lands.
        let icon = match (self.wake, self.fire_anim) {
            (Some(s), _) => {
                let [scale, rot] = kf(
                    since(now, s) / 0.54,
                    &[
                        (0.0, [0.55, -16.0], POP),
                        (0.5, [1.2, 6.0], EIO),
                        (0.78, [0.95, -2.0], EIO),
                        (1.0, [1.0, 0.0], L),
                    ],
                );
                [0.0, 0.0, scale, scale, rot]
            }
            (None, Some(s)) => {
                let [ty, sx, sy] = kf(
                    since(now, s) / 0.52,
                    &[
                        (
                            0.0,
                            [0.0, 1.0, 1.0],
                            Easing::CubicBezier(0.3, 0.0, 0.3, 1.0),
                        ),
                        (
                            0.22,
                            [1.0, 1.14, 0.8],
                            Easing::CubicBezier(0.2, 0.7, 0.4, 1.0),
                        ),
                        (
                            0.5,
                            [-3.0, 0.92, 1.1],
                            Easing::CubicBezier(0.5, 0.0, 0.9, 0.6),
                        ),
                        (0.74, [0.0, 1.06, 0.94], Easing::EASE_OUT),
                        (1.0, [0.0, 1.0, 1.0], L),
                    ],
                );
                [0.0, ty, sx, sy, 0.0]
            }
            (None, None) => [0.0, 0.0, 1.0, 1.0, 0.0],
        };
        // The label follows a beat later (overlapping action).
        let label = match (self.wake, self.fire_anim) {
            (Some(s), _) => {
                let t = (since(now, s) - 0.07) / 0.46;
                if (0.0..=1.0).contains(&t) {
                    let [ty, scale] = kf(
                        t,
                        &[
                            (0.0, [4.0, 0.94], POP),
                            (0.55, [-1.5, 1.03], EIO),
                            (1.0, [0.0, 1.0], L),
                        ],
                    );
                    [0.0, ty, 1.0, scale]
                } else {
                    [0.0, 0.0, 1.0, 1.0]
                }
            }
            (None, Some(s)) => {
                let t = (since(now, s) - 0.06) / 0.46;
                if (0.0..=1.0).contains(&t) {
                    let [tx, sx] = kf(
                        t,
                        &[
                            (0.0, [0.0, 1.0], Easing::CubicBezier(0.4, 0.0, 0.6, 1.0)),
                            (0.35, [-5.0, 0.92], Easing::CubicBezier(0.3, 0.7, 0.4, 1.0)),
                            (0.72, [1.0, 1.01], EIO),
                            (1.0, [0.0, 1.0], L),
                        ],
                    );
                    [tx, 0.0, sx, 1.0]
                } else {
                    [0.0, 0.0, 1.0, 1.0]
                }
            }
            (None, None) => [0.0, 0.0, 1.0, 1.0],
        };

        let tilt = self.tilt.value(now);
        let animating = self.tween.is_some()
            || self.phase == Phase::Tearing
            || (self.phase == Phase::Peeling && self.follow.active && !self.follow_settled())
            || self.flick_at.is_some()
            || self.press.is_animating(now)
            || self.content.is_animating(now)
            || self.hover.is_animating(now)
            || self.lid.is_animating(now)
            || self.red.is_animating(now)
            || !self.tilt.is_settled()
            || self.glare.is_some()
            || self.live_glare.is_some()
            || flight.is_some()
            || self.reseal.is_some()
            || self.wake.is_some()
            || self.fire_anim.is_some()
            || self.scale_anim.is_some()
            || !self.shudders.is_empty()
            || self.tension_anim.is_some_and(|a| !a.settled(now));

        Frame {
            phase: self.phase,
            offset,
            squash,
            content: self.content.value(now).clamp(0.0, 1.0),
            hover: self.hover.value(now).clamp(0.0, 1.0),
            lid: self.lid.value(now),
            red: self.red.value(now).clamp(0.0, 1.0),
            press_live: if self.press_live {
                p.clamp(0.0, 1.0)
            } else {
                0.0
            },
            tilt,
            icon,
            label,
            live_glare,
            land,
            seal: seal_shown.then_some(SealPaint {
                q: self.q,
                fast: self.speed.2,
                glue: self.glue.1,
                threshold: self.tear_threshold,
                label: seal_label,
                serial: self.serial,
                serial_font,
                glare,
                serial_roll,
                glints,
                overlay,
                squash,
            }),
            seal_opacity,
            grabbing: self.drag.is_some(),
            animating,
        }
    }
}

struct Frame {
    phase: Phase,
    offset: V2,
    squash: V2,
    content: f32,
    hover: f32,
    lid: f32,
    red: f32,
    press_live: f32,
    tilt: f32,
    /// tx, ty, scale x, scale y, rotation (deg), about the icon's bottom centre.
    icon: [f32; 5],
    /// tx, ty, scale x (of glyph positions), scale, about the label's left edge.
    label: [f32; 4],
    live_glare: Option<(f32, f32)>,
    land: Option<[f32; 5]>,
    seal: Option<SealPaint>,
    seal_opacity: f32,
    grabbing: bool,
    animating: bool,
}

// ---------------------------------------------------------------------------
// Painting
// ---------------------------------------------------------------------------

fn black(a: f32) -> Hsla {
    rgb_a(0x000000, a)
}

fn white(a: f32) -> Hsla {
    rgb_a(0xffffff, a)
}

fn mix(a: Hsla, b: Hsla, t: f32) -> Hsla {
    let (a, b) = (Rgba::from(a), Rgba::from(b));
    Rgba {
        r: lerp(a.r, b.r, t),
        g: lerp(a.g, b.g, t),
        b: lerp(a.b, b.b, t),
        a: lerp(a.a, b.a, t),
    }
    .into()
}

/// Samples gradient stops `(offset, 0xRRGGBB, alpha)`.
fn sample_stops(stops: &[(f32, u32, f32)], t: f32) -> Hsla {
    let t = t.clamp(0.0, 1.0);
    for pair in stops.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        if t <= b.0 {
            let f = (t - a.0) / (b.0 - a.0).max(1e-6);
            return mix(rgb_a(a.1, a.2), rgb_a(b.1, b.2), f);
        }
    }
    let last = stops[stops.len() - 1];
    rgb_a(last.1, last.2)
}

/// A CSS box-shadow (GPUI's blur radius is the gaussian sigma, half of CSS's).
fn shadow(x: f32, y: f32, blur: f32, spread: f32, color: Hsla, inset: bool) -> BoxShadow {
    BoxShadow {
        color,
        offset: point(px(x), px(y)),
        blur_radius: px(blur / 2.0),
        spread_radius: px(spread),
        inset,
    }
}

/// The angle to hand GPUI for a CSS gradient angle on a `w`×`h` box: GPUI
/// stretches the gradient direction to the box's aspect, CSS doesn't.
fn gpui_angle(css: f32, w: f32, h: f32) -> f32 {
    let (s, c) = css.to_radians().sin_cos();
    let (s, c) = if w > h {
        (s, c * w / h.max(1.0))
    } else {
        (s * h / w.max(1.0), c)
    };
    s.atan2(c).to_degrees()
}

fn fill_poly(window: &mut Window, points: &[V2], color: impl Into<Background>) {
    if points.len() < 3 {
        return;
    }
    let mut b = PathBuilder::fill();
    let pts: Vec<_> = points.iter().map(|&p| pt(p)).collect();
    b.add_polygon(&pts, true);
    if let Ok(path) = b.build() {
        window.paint_path(path, color);
    }
}

fn stroke_options(width: f32, round: bool) -> StrokeOptions {
    StrokeOptions::default()
        .with_line_width(width)
        .with_line_cap(if round { LineCap::Round } else { LineCap::Butt })
        .with_line_join(LineJoin::Round)
}

pub(crate) fn stroke_runs(
    window: &mut Window,
    runs: &[(Vec<V2>, bool)],
    width: f32,
    round: bool,
    color: impl Into<Background>,
) {
    if width <= 0.0 || runs.iter().all(|(r, _)| r.len() < 2) {
        return;
    }
    let mut b =
        PathBuilder::stroke(px(width)).with_style(PathStyle::Stroke(stroke_options(width, round)));
    for (run, closed) in runs {
        if run.len() < 2 {
            continue;
        }
        b.move_to(pt(run[0]));
        for &p in &run[1..] {
            b.line_to(pt(p));
        }
        if *closed {
            b.close();
        }
    }
    if let Ok(path) = b.build() {
        window.paint_path(path, color);
    }
}

fn map_runs(runs: Vec<(Vec<V2>, bool)>, map: &impl Fn(V2) -> V2) -> Vec<(Vec<V2>, bool)> {
    runs.into_iter()
        .map(|(run, closed)| (run.into_iter().map(map).collect(), closed))
        .collect()
}

/// An icon path, flattened and mapped to the window, filled.
fn svg_fill(d: &str, map: &impl Fn(V2) -> V2) -> Option<Path<Pixels>> {
    let mut b = PathBuilder::fill();
    let mut any = false;
    for (points, _) in svg_polylines(d) {
        if points.len() >= 3 {
            let pts: Vec<_> = points.into_iter().map(|p| pt(map(p))).collect();
            b.add_polygon(&pts, true);
            any = true;
        }
    }
    any.then(|| b.build().ok()).flatten()
}

/// An icon path, flattened and mapped to the window, stroked with round caps and joins.
fn svg_stroke(d: &str, width: f32, map: &impl Fn(V2) -> V2) -> Option<Path<Pixels>> {
    let mut b =
        PathBuilder::stroke(px(width)).with_style(PathStyle::Stroke(stroke_options(width, true)));
    let mut any = false;
    for (points, closed) in svg_polylines(d) {
        if points.len() < 2 {
            continue;
        }
        b.move_to(pt(map(points[0])));
        for &p in &points[1..] {
            b.line_to(pt(map(p)));
        }
        if closed {
            b.close();
        }
        any = true;
    }
    any.then(|| b.build().ok()).flatten()
}

fn shape(window: &mut Window, text: SharedString, font: Font, size: f32) -> ShapedLine {
    let run = TextRun {
        len: text.len(),
        font,
        color: gpui::black(),
        background_color: None,
        underline: None,
        strikethrough: None,
    };
    window
        .text_system()
        .shape_line(text, px(size), &[run], None)
}

fn glyph_count(line: &ShapedLine) -> usize {
    line.runs.iter().map(|r| r.glyphs.len()).sum()
}

/// Width of a shaped line with CSS letter-spacing (added after every glyph).
fn spaced_width(line: &ShapedLine, letter: f32) -> f32 {
    line.width.as_f32() + letter * glyph_count(line) as f32
}

/// Paints a shaped line glyph by glyph. `left` is where the text starts and `cy`
/// its vertical centre, in the space `map` takes to the window; `scale` is that
/// map's local zoom. GPUI can't rotate glyphs, so they stay upright.
#[allow(clippy::too_many_arguments)]
fn paint_line(
    window: &mut Window,
    line: &ShapedLine,
    size: f32,
    letter: f32,
    (left, cy): V2,
    color: Hsla,
    map: &impl Fn(V2) -> V2,
    scale: f32,
) {
    if color.a <= 0.002 || size * scale <= 0.5 {
        return;
    }
    let baseline = cy + (line.ascent - line.descent).as_f32() / 2.0;
    let mut i = 0;
    for run in &line.runs {
        for glyph in &run.glyphs {
            let at = map((
                left + glyph.position.x.as_f32() + letter * i as f32,
                baseline,
            ));
            i += 1;
            let at = point(px(at.0), px(at.1));
            if glyph.is_emoji {
                window
                    .paint_emoji(at, run.font_id, glyph.id, px(size * scale))
                    .ok();
            } else {
                window
                    .paint_glyph(at, run.font_id, glyph.id, px(size * scale), color)
                    .ok();
            }
        }
    }
}

/// The part of the seal still stuck down, in window space. Printed artwork is
/// only painted inside it.
struct Clip {
    poly: Vec<V2>,
    orientation: f32,
    lo: V2,
    hi: V2,
}

impl Clip {
    fn new(poly: Vec<V2>) -> Self {
        let lo = poly.iter().fold((f32::INFINITY, f32::INFINITY), |a, p| {
            (a.0.min(p.0), a.1.min(p.1))
        });
        let hi = poly
            .iter()
            .fold((f32::NEG_INFINITY, f32::NEG_INFINITY), |a, p| {
                (a.0.max(p.0), a.1.max(p.1))
            });
        Self {
            orientation: signed_area(&poly).signum(),
            poly,
            lo,
            hi,
        }
    }

    fn contains(&self, p: V2) -> bool {
        let n = self.poly.len();
        (0..n).all(|i| {
            let a = self.poly[i];
            let b = self.poly[(i + 1) % n];
            self.orientation * cross(sub(b, a), sub(p, a)) >= -1e-3
        })
    }

    /// Where the horizontal line at `y` crosses the region.
    fn chord(&self, y: f32) -> Option<(f32, f32)> {
        let n = self.poly.len();
        let (mut lo, mut hi) = (f32::INFINITY, f32::NEG_INFINITY);
        for i in 0..n {
            let a = self.poly[i];
            let b = self.poly[(i + 1) % n];
            if (a.1 - y) * (b.1 - y) <= 0.0 && a.1 != b.1 {
                let x = lerp(a.0, b.0, (y - a.1) / (b.1 - a.1));
                lo = lo.min(x);
                hi = hi.max(x);
            }
        }
        (lo <= hi).then_some((lo, hi))
    }
}

/// Paints `paint` clipped to `clip`. A content mask is a rectangle, so an
/// element straddling the fold is painted once per thin strip, each strip
/// masked to the part of its row that is inside the clip on both its edges.
fn paint_clipped(
    window: &mut Window,
    clip: Option<&Clip>,
    (lo, hi): (V2, V2),
    paint: &mut dyn FnMut(&mut Window),
) {
    let Some(clip) = clip else {
        paint(window);
        return;
    };
    if clip.poly.len() < 3
        || hi.0 < clip.lo.0
        || lo.0 > clip.hi.0
        || hi.1 < clip.lo.1
        || lo.1 > clip.hi.1
    {
        return;
    }
    if [lo, (hi.0, lo.1), hi, (lo.0, hi.1)]
        .iter()
        .all(|&p| clip.contains(p))
    {
        paint(window);
        return;
    }
    // Strip edges sit exactly on device pixels: GPUI rounds a mask's top down and
    // its bottom up, so off-pixel edges would make neighbouring strips overlap.
    let sf = window.scale_factor().max(0.1);
    let step = (STRIP * sf).round().max(1.0);
    let nudge = 0.01 / sf;
    let mut row = (lo.1.max(clip.lo.1) * sf).floor();
    let end = hi.1.min(clip.hi.1) * sf;
    while row < end {
        let (y0, y1) = (row / sf, (row + step) / sf);
        let top = clip.chord(y0.max(clip.lo.1 + 0.01));
        let bottom = clip.chord(y1.min(clip.hi.1 - 0.01));
        if let (Some(a), Some(b)) = (top, bottom) {
            let (x0, x1) = (a.0.max(b.0).max(lo.0), a.1.min(b.1).min(hi.0));
            if x1 > x0 {
                let bounds = Bounds::from_corners(
                    point(px(x0), px(y0 + nudge)),
                    point(px(x1), px(y1 - nudge)),
                );
                window.with_content_mask(Some(ContentMask { bounds }), |window| paint(window));
            }
        }
        row += step;
    }
}

/// Axis-aligned window-space box of a seal-space box.
fn screen_box(map: &impl Fn(V2) -> V2, lo: V2, hi: V2) -> (V2, V2) {
    let corners = [lo, (hi.0, lo.1), hi, (lo.0, hi.1)].map(map);
    let min = corners.iter().fold((f32::INFINITY, f32::INFINITY), |a, p| {
        (a.0.min(p.0), a.1.min(p.1))
    });
    let max = corners
        .iter()
        .fold((f32::NEG_INFINITY, f32::NEG_INFINITY), |a, p| {
            (a.0.max(p.0), a.1.max(p.1))
        });
    (min, max)
}

/// Cheap, stable per-index noise in 0..1.
fn hash(i: u32) -> f32 {
    let mut x = i.wrapping_mul(0x9e37_79b9) ^ 0x85eb_ca6b;
    x ^= x >> 15;
    x = x.wrapping_mul(0x2c1b_3c6d);
    x ^= x >> 12;
    (x & 0xffff) as f32 / 65535.0
}

/// Runs of the security print grouped by ink and tab-fade step.
type InkRuns = Vec<((Ink, usize), Vec<(Vec<V2>, bool)>)>;

/// Which ink a stroke of the security print is drawn in.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Ink {
    Letter,
    Mark,
    Wave,
}

/// One tile of the security print on the back, in pattern space: two crossing
/// guilloche waves like the line work on a banknote, then a staggered grid of
/// widely spaced VOID lettering and small "void" marks (a circle struck through).
/// The letters are drawn as strokes so they can turn with the paper.
fn void_tile(tk: f32) -> Vec<(Vec<V2>, bool, Ink)> {
    let (tw, th) = (34.0 * tk, 17.0 * tk);
    let size = 5.2 * tk;
    let mut out = Vec::new();
    // Waves sit between the rows (and on the tile's edge, drawn twice so it wraps).
    let amp = 1.5 * tk;
    for cy in [th / 2.0, 0.0, th] {
        for a in [amp, -amp] {
            let mut wave = Vec::with_capacity(17);
            for (x0, ctrl_y, x1) in [(0.0, cy - a * 2.0, tw / 2.0), (tw / 2.0, cy + a * 2.0, tw)] {
                let c = ((x0 + x1) / 2.0, ctrl_y);
                for s in 0..=8 {
                    if s == 0 && !wave.is_empty() {
                        continue;
                    }
                    let t = s as f32 / 8.0;
                    let u = 1.0 - t;
                    wave.push(add(
                        add(mul((x0, cy), u * u), mul(c, 2.0 * u * t)),
                        mul((x1, cy), t * t),
                    ));
                }
            }
            out.push((wave, false, Ink::Wave));
        }
    }
    // VOID, bold and letter-spaced, centred on `y`.
    let cap = size * 0.72;
    let stroke = size * 0.15;
    let spacing = size * 0.22 + size * 0.06;
    let word = |x: f32, y: f32, out: &mut Vec<(Vec<V2>, bool, Ink)>| {
        let (top, bottom) = (y - cap / 2.0 + stroke / 2.0, y + cap / 2.0 - stroke / 2.0);
        let mut x = x;
        let wv = size * 0.6;
        out.push((
            vec![(x, top), (x + wv / 2.0, bottom), (x + wv, top)],
            false,
            Ink::Letter,
        ));
        x += wv + spacing;
        let wo = size * 0.66;
        let (rx, ry) = (wo / 2.0 - stroke / 2.0, (bottom - top) / 2.0);
        let o: Vec<V2> = (0..12)
            .map(|i| {
                let a = i as f32 / 12.0 * std::f32::consts::TAU;
                (x + wo / 2.0 + a.cos() * rx, y + a.sin() * ry)
            })
            .collect();
        out.push((o, true, Ink::Letter));
        x += wo + spacing;
        out.push((vec![(x, top), (x, bottom)], false, Ink::Letter));
        x += stroke + spacing;
        let wd = size * 0.6;
        let bowl = wd * 0.32;
        let mut d = vec![(x, top), (x + bowl, top)];
        let (rx, ry) = (wd - bowl - stroke / 2.0, (bottom - top) / 2.0);
        for i in 1..8 {
            let a = -std::f32::consts::FRAC_PI_2 + i as f32 / 8.0 * std::f32::consts::PI;
            d.push((x + bowl + a.cos() * rx, y + a.sin() * ry));
        }
        d.extend([(x + bowl, bottom), (x, bottom)]);
        out.push((d, true, Ink::Letter));
    };
    let mark = |x: f32, y: f32, out: &mut Vec<(Vec<V2>, bool, Ink)>| {
        let r = 1.9 * tk;
        let d = r * 0.7;
        let circle: Vec<V2> = (0..12)
            .map(|i| {
                let a = i as f32 / 12.0 * std::f32::consts::TAU;
                (x + a.cos() * r, y + a.sin() * r)
            })
            .collect();
        out.push((circle, true, Ink::Mark));
        out.push((vec![(x - d, y + d), (x + d, y - d)], false, Ink::Mark));
    };
    let (row1, row2) = (th * 0.25, th * 0.75);
    word(tw * 0.06, row1, &mut out);
    mark(tw * 0.83, row1, &mut out);
    mark(tw * 0.33, row2, &mut out);
    word(tw * 0.56, row2, &mut out);
    word(tw * 0.56 - tw, row2, &mut out);
    out
}

/// A four-point twinkle: curved diamond arms meeting at the centre.
fn star(center: V2, r: f32, rot: f32) -> Vec<V2> {
    let (s, c) = rot.to_radians().sin_cos();
    let arms = [(0.0, -r), (r, 0.0), (0.0, r), (-r, 0.0)];
    let mut points = Vec::with_capacity(24);
    for i in 0..4 {
        let (p0, p1) = (arms[i], arms[(i + 1) % 4]);
        for step in 0..6 {
            let t = step as f32 / 6.0;
            let p = add(mul(p0, (1.0 - t) * (1.0 - t)), mul(p1, t * t));
            points.push(add(center, (p.0 * c - p.1 * s, p.0 * s + p.1 * c)));
        }
    }
    points
}

#[derive(Clone)]
struct SealPaint {
    q: V2,
    fast: f32,
    glue: f32,
    threshold: f32,
    label: SharedString,
    serial: u32,
    serial_font: Option<SharedString>,
    /// Eased progress, opacity and hologram angle of the glare.
    glare: Option<(f32, f32, f32)>,
    /// Serial number's y offset and opacity as it rolls over.
    serial_roll: (f32, f32),
    /// Scale, rotation (deg) and opacity of each twinkle.
    glints: [Option<[f32; 3]>; 2],
    overlay: Overlay,
    squash: V2,
}

fn paint_seal(button: Bounds<Pixels>, p: &SealPaint, window: &mut Window) {
    let (bw, bh) = (button.size.width.as_f32(), button.size.height.as_f32());
    let (w, h) = ((bw - INSET * 2.0).max(1.0), (bh - INSET * 2.0).max(1.0));
    let k = h / DESIGN_HEIGHT;
    let tk = k.sqrt();
    let origin = (button.origin.x.as_f32(), button.origin.y.as_f32());
    let (sq, pivot, ov) = (p.squash, (bw * 0.5, bh * 0.8), p.overlay);
    let map = move |s: V2| -> V2 {
        let o = ov.apply(s);
        let b = (o.0 + INSET, o.1 + INSET);
        (
            origin.0 + pivot.0 + (b.0 - pivot.0) * sq.0,
            origin.1 + pivot.1 + (b.1 - pivot.1) * sq.1,
        )
    };
    let unit = |at: V2| length(sub(map((at.0, at.1 + 1.0)), map(at)));
    let mapped = |pts: &[V2]| -> Vec<V2> { pts.iter().map(|&q| map(q)).collect() };

    let cy = h / 2.0;
    let rx = 8.0 * k;
    let rect = [(0.0, 0.0), (w, 0.0), (w, h), (0.0, h)];
    let rounded = rounded_rect((0.0, 0.0), w, h, rx, 6);
    let fold = Fold::new(p.q, w);
    let mut crossings = Vec::new();
    let (stuck, lift, lifted) = match fold {
        Some(f) => {
            clip_polygon(&rect, |q| f.side(q), Some(&mut crossings));
            let lifted_rect = clip_polygon(&rect, |q| -f.side(q), None);
            (
                clip_polygon(&rounded, |q| f.side(q), None),
                clip_polygon(&rounded, |q| -f.side(q), None),
                signed_area(&lifted_rect).abs() / (w * h),
            )
        }
        None => (rounded.clone(), Vec::new(), 0.0),
    };
    let clip = fold.map(|_| Clip::new(mapped(&stuck)));
    let clip = clip.as_ref();
    let stuck_ok = stuck.len() >= 3;

    // Front face: what is still stuck down, sitting on the button with a contact shadow.
    if stuck_ok {
        for (dy, a) in [(0.5, 0.45), (1.0, 0.16), (1.7, 0.08)] {
            let shifted: Vec<V2> = stuck.iter().map(|&q| map((q.0, q.1 + dy))).collect();
            fill_poly(window, &shifted, black(a));
        }
        // Satin pearl-silver, lit from above.
        fill_poly(
            window,
            &mapped(&stuck),
            linear_gradient(
                180.0,
                linear_color_stop(gpui::rgb(0xfdfdfd), 0.0),
                linear_color_stop(gpui::rgb(0xd4d8dd), 1.0),
            ),
        );
        // Brushed foil: fine streaks along the label, some lighter, some darker.
        let (mut light, mut dark) = (Vec::new(), Vec::new());
        for i in 0..18u32 {
            let y = (i as f32 + 0.5) / 18.0 * h + (hash(i) - 0.5) * h / 18.0 * 0.8;
            let x0 = hash(i + 101) * w * 0.55;
            let x1 = (x0 + w * (0.25 + 0.5 * hash(i + 211))).min(w);
            let runs = clip_polyline(&[(x0, y), (x1, y)], false, &stuck);
            if i % 2 == 0 {
                light.extend(map_runs(runs, &map));
            } else {
                dark.extend(map_runs(runs, &map));
            }
        }
        stroke_runs(window, &light, 0.5, false, white(0.45));
        stroke_runs(window, &dark, 0.5, false, rgb_a(0x6b7280, 0.07));
        // One soft sheen across the satin.
        let v = (w, h * 1.6);
        let vv = dot(v, v);
        let along = |q: V2| dot(q, v) / vv;
        for i in 0..6 {
            let (a, b) = (
                0.18 + 0.28 * i as f32 / 6.0,
                0.18 + 0.28 * (i + 1) as f32 / 6.0,
            );
            let t = (a + b) / 2.0;
            let alpha = 0.5 * (1.0 - ((t - 0.32) / 0.14).abs()).max(0.0);
            let band = clip_polygon(
                &clip_polygon(&stuck, |q| along(q) - a, None),
                |q| b - along(q),
                None,
            );
            fill_poly(window, &mapped(&band), white(alpha));
        }
        // Lit top edge, the stock's thickness along the bottom, and a fine outline.
        let top = clip_polyline(&[(rx * 0.75, 0.875), (w - rx * 0.75, 0.875)], false, &stuck);
        stroke_runs(window, &map_runs(top, &map), 0.75, true, white(1.0));
        let edge = rounded_rect((0.5, 0.5), w - 1.0, h - 1.0, rx - 0.5, 6);
        let mut bands: [Vec<(Vec<V2>, bool)>; 3] = Default::default();
        for i in 0..edge.len() {
            let (a, b) = (edge[i], edge[(i + 1) % edge.len()]);
            let t = (a.1 + b.1) / 2.0 / h;
            let band = if t < 0.6 {
                continue;
            } else if t < 0.8 {
                0
            } else if t < 0.93 {
                1
            } else {
                2
            };
            bands[band].extend(map_runs(clip_polyline(&[a, b], false, &stuck), &map));
        }
        for (runs, alpha) in bands.iter().zip([0.05, 0.15, 0.3]) {
            stroke_runs(window, runs, 1.0, true, rgb_a(0x1d2128, alpha));
        }
        let outline = rounded_rect((0.25, 0.25), w - 0.5, h - 0.5, rx - 0.25, 6);
        stroke_runs(
            window,
            &map_runs(clip_polyline(&outline, true, &stuck), &map),
            0.5,
            true,
            black(0.22),
        );

        // Printed security frame: a fine rule just inside the edge and a hairline inside it.
        let frame_inset = 2.7 * k;
        let frame_rule = frame_inset + 2.05 * tk;
        let outer = rounded_rect(
            (frame_inset, frame_inset),
            w - frame_inset * 2.0,
            h - frame_inset * 2.0,
            (rx - frame_inset).max(0.5),
            6,
        );
        stroke_runs(
            window,
            &map_runs(clip_polyline(&outer, true, &stuck), &map),
            0.55 * unit((w / 2.0, cy)),
            true,
            rgb_a(0x6f7782, 0.3),
        );
        let inner = rounded_rect(
            (frame_rule, frame_rule),
            w - frame_rule * 2.0,
            h - frame_rule * 2.0,
            (rx - frame_rule).max(0.5),
            6,
        );
        stroke_runs(
            window,
            &map_runs(clip_polyline(&inner, true, &stuck), &map),
            0.4 * unit((w / 2.0, cy)),
            true,
            rgb_a(0x7a828d, 0.22),
        );

        // Holographic roundel, engraved with fine rings, carrying a padlock.
        let orb = 8.0 * k;
        let ex = 16.0 * k;
        let holo = p.glare.map_or(0.0, |g| g.2);
        let open = {
            let span = p.threshold * 0.9 - 0.02;
            if span <= 0.0 {
                if lifted > 0.02 { 1.0 } else { 0.0 }
            } else {
                ((lifted - 0.02) / span).clamp(0.0, 1.0)
            }
        };
        // The padlock unlocks as the seal comes away, eased at both ends.
        let rise = SHACKLE_RISE * open * open * (3.0 - 2.0 * open);
        let lock_unit = 1.31 * orb / 24.0;
        let (lx, ly) = (ex - 0.656 * orb, cy - 0.69 * orb);
        let lock_map = |q: V2| map((lx + q.0 * lock_unit, ly + q.1 * lock_unit));
        let s = unit((ex, cy));
        let lock_color = gpui::rgb(0x3a404b);
        let lock_body = svg_fill(LOCK_BODY, &lock_map);
        let lock_lines = svg_stroke(LOCK_LINES, 2.2 * lock_unit * s, &lock_map);
        let lock_shackle = svg_stroke(&shackle(rise), 2.2 * lock_unit * s, &lock_map);
        let center = map((ex, cy));
        let circle = |r: f32| Bounds::centered_at(pt(center), gpui::size(px(r * 2.0), px(r * 2.0)));
        let ring = |window: &mut Window, r: f32, width: f32, color: Hsla| {
            let outer = r + width / 2.0;
            window.paint_quad(quad(
                circle(outer),
                Corners::all(px(outer)),
                transparent_black(),
                px(width),
                color,
                Default::default(),
            ));
        };
        paint_clipped(
            window,
            clip,
            screen_box(
                &map,
                (ex - orb - 1.0, cy - orb - 1.0),
                (ex + orb + 1.0, cy + orb + 1.0),
            ),
            &mut |window| {
                let r = orb * s;
                window.paint_quad(quad(
                    circle(r),
                    Corners::all(px(r)),
                    linear_gradient(
                        135.0 + holo,
                        linear_color_stop(gpui::rgb(0xf9d3e3), 0.0),
                        linear_color_stop(gpui::rgb(0xc8efde), 1.0),
                    ),
                    px(0.0),
                    transparent_black(),
                    Default::default(),
                ));
                window.paint_quad(quad(
                    circle(r),
                    Corners::all(px(r)),
                    linear_gradient(
                        45.0 + holo,
                        linear_color_stop(rgb_a(0xcdeaf7, 0.55), 0.0),
                        linear_color_stop(rgb_a(0xfbefc4, 0.55), 1.0),
                    ),
                    px(0.0),
                    transparent_black(),
                    Default::default(),
                ));
                for f in [0.3, 0.45, 0.6, 0.75, 0.9] {
                    ring(window, f * r, 0.3 * s, white(0.45));
                }
                // A lit top-left.
                for (f, a) in [(0.6, 0.22), (0.38, 0.3)] {
                    let c = add(center, (-0.18 * r, -0.24 * r));
                    let rr = f * r;
                    window.paint_quad(quad(
                        Bounds::centered_at(pt(c), gpui::size(px(rr * 2.0), px(rr * 2.0))),
                        Corners::all(px(rr)),
                        white(a),
                        px(0.0),
                        transparent_black(),
                        Default::default(),
                    ));
                }
                ring(window, r - 0.4 * s, 0.6 * s, white(0.85));
                ring(window, r + 0.15 * s, 0.5 * s, black(0.18));
                if let Some(path) = lock_body.clone() {
                    window.paint_path(path, lock_color.opacity(0.28));
                }
                for path in [lock_lines.clone(), lock_shackle.clone()]
                    .into_iter()
                    .flatten()
                {
                    window.paint_path(path, lock_color);
                }
            },
        );

        // Label, debossed: a white underprint catches the light below the ink.
        let mut font = window.text_style().font();
        font.weight = FontWeight::SEMIBOLD;
        let label_size = 13.0 * tk;
        let label = shape(window, p.label.clone(), font.clone(), label_size);
        let label_w = label.width.as_f32();
        let label_x = 30.0 * k;
        let stub_w = 50.0 * tk;
        let stub_x = w - stub_w;
        // Drop the serial stub rather than let it crowd a long label on a narrow button.
        let show_stub = label_x + label_w + 10.0 < stub_x;
        let left = if show_stub {
            label_x
        } else {
            (label_x - 4.0 * k + w - 8.0 * k) / 2.0 - label_w / 2.0
        };
        let ls = unit((left, cy));
        paint_clipped(
            window,
            clip,
            screen_box(
                &map,
                (left, cy - label_size * 0.7),
                (left + label_w, cy + label_size * 0.7 + 0.8 * tk),
            ),
            &mut |window| {
                paint_line(
                    window,
                    &label,
                    label_size,
                    0.0,
                    (left, cy + 0.8 * tk),
                    white(0.8),
                    &map,
                    ls,
                );
                paint_line(
                    window,
                    &label,
                    label_size,
                    0.0,
                    (left, cy),
                    rgb_a(0x15171c, 1.0),
                    &map,
                    ls,
                );
            },
        );

        // Perforated serial stub on the right.
        if show_stub {
            let (y0, y1) = (frame_rule, h - frame_rule);
            for (x, color, width) in [(stub_x + 0.6, white(1.0), 0.6), (stub_x, black(0.28), 0.6)] {
                let runs: Vec<(Vec<V2>, bool)> = dashes((x, y0), (x, y1), 1.1, 1.9)
                    .into_iter()
                    .flat_map(|d| clip_polyline(&d, false, &stuck))
                    .collect();
                stroke_runs(window, &map_runs(runs, &map), width * ls, false, color);
            }
            let caption_size = 5.2 * tk;
            let caption = shape(window, "SERIAL".into(), font.clone(), caption_size);
            let caption_letter = caption_size * 0.2;
            let mut serial_font = window.text_style().font();
            serial_font.weight = FontWeight::MEDIUM;
            if let Some(family) = p.serial_font.clone() {
                serial_font.family = family;
            }
            let serial_size = 9.5 * tk;
            let serial = shape(
                window,
                p.serial.to_string().into(),
                serial_font,
                serial_size,
            );
            let middle = stub_x + stub_w * 0.44;
            let (roll_y, roll_opacity) = p.serial_roll;
            paint_clipped(
                window,
                clip,
                screen_box(&map, (stub_x, frame_rule), (w, h - frame_rule)),
                &mut |window| {
                    paint_line(
                        window,
                        &caption,
                        caption_size,
                        caption_letter,
                        (
                            middle - spaced_width(&caption, caption_letter) / 2.0,
                            cy - 5.0 * tk,
                        ),
                        rgb_a(0x8a9099, 1.0),
                        &map,
                        ls,
                    );
                    paint_line(
                        window,
                        &serial,
                        serial_size,
                        0.0,
                        (middle - serial.width.as_f32() / 2.0, cy + 4.0 * tk + roll_y),
                        rgb_a(0x3f4550, roll_opacity),
                        &map,
                        ls,
                    );
                },
            );
        }

        // The glare: a soft band of light shimmering across the foil.
        if let Some((e, opacity, _)) = p.glare {
            let reach = 28.0 * k;
            let tx = -reach + (w + 2.0 * reach) * e;
            let (sin, cos) = 20.0_f32.to_radians().sin_cos();
            let across = |q: V2| (q.0 - tx) * cos + (q.1 - cy) * sin;
            let half = 14.0 * k;
            let stops = [
                (0.0, 0xffffff, 0.0),
                (0.3, 0xcfe6ff, 0.35),
                (0.5, 0xffffff, 0.85),
                (0.7, 0xffd9ea, 0.35),
                (1.0, 0xffffff, 0.0),
            ];
            const BANDS: usize = 8;
            for i in 0..BANDS {
                let a = -half + 2.0 * half * i as f32 / BANDS as f32;
                let b = -half + 2.0 * half * (i + 1) as f32 / BANDS as f32;
                let color = sample_stops(&stops, (i as f32 + 0.5) / BANDS as f32);
                let band = clip_polygon(
                    &clip_polygon(&stuck, |q| across(q) - a, None),
                    |q| b - across(q),
                    None,
                );
                fill_poly(window, &mapped(&band), color.opacity(0.55 * opacity));
            }
        }
    }

    if let Some(f) = fold
        && lift.len() >= 3
    {
        let scale = k;
        // Shadow the lifted flap casts: the higher it stands, the further it falls,
        // spreads, softens and fades. Light comes from above.
        let height = (f.len / (h * 2.4)).min(1.0);
        let drop = 1.6 + 3.4 * height;
        let spread = 1.0 + 0.05 * height;
        let shadow_pivot = add(f.mid, mul(f.u, 2.0));
        let shift = (f.u.0 * drop, 1.4 * scale + 3.2 * height + f.u.1 * drop);
        let base: Vec<V2> = lift
            .iter()
            .map(|&q| {
                add(
                    add(shadow_pivot, mul(sub(f.reflect(q), shadow_pivot), spread)),
                    shift,
                )
            })
            .collect();
        let alpha = 0.34 - 0.12 * height;
        let blur = 1.2 + 2.4 * height;
        let c = centroid(&base);
        for (grow, a) in [
            (-blur * 0.4, 0.45),
            (0.0, 0.3),
            (blur * 0.6, 0.15),
            (blur * 1.2, 0.1),
        ] {
            let poly: Vec<V2> = base
                .iter()
                .map(|&q| {
                    let d = sub(q, c);
                    map(add(q, mul(d, grow / length(d).max(1e-3))))
                })
                .collect();
            fill_poly(window, &poly, black(alpha * a));
        }

        // The lifted flap, mirrored across the fold: everything is drawn where it sits
        // on the seal, so the mirror puts it on the right patch of the back.
        let flap = |q: V2| map(f.reflect(q));
        let flap_unit = unit(f.mid);
        let depth = |q: V2| -f.side(q);
        let half = f.len / 2.0;
        // Frosted adhesive coating: brightest at the crease, shading off towards the tip.
        let back = [
            (0.0, 0xffffff, 1.0),
            (0.3, 0xeef0f3, 1.0),
            (0.75, 0xdde1e6, 1.0),
            (1.0, 0xc8cdd4, 1.0),
        ];
        let flap_poly: Vec<V2> = lift.iter().map(|&q| flap(q)).collect();
        fill_poly(window, &flap_poly, sample_stops(&back, 0.04));
        const BANDS: usize = 7;
        for i in 1..BANDS {
            // Each band covers everything beyond it, so the bands never leave seams.
            let a = half * i as f32 / BANDS as f32;
            let band = clip_polygon(&lift, |q| depth(q) - a, None);
            let color = sample_stops(&back, (i as f32 + 0.5) / BANDS as f32);
            let pts: Vec<V2> = band.iter().map(|&q| flap(q)).collect();
            fill_poly(window, &pts, color);
        }

        // The security print, faint in soft red, pre-flipped across the usual fold so
        // it reads true when the corner is pulled down and to the left.
        let flip_u = {
            let l = 0.82_f32.hypot(0.57);
            (-0.82 / l, 0.57 / l)
        };
        let flip = |q: V2| sub(q, mul(flip_u, 2.0 * dot(q, flip_u)));
        let (tile_w, tile_h) = (34.0 * tk, 17.0 * tk);
        let tile = void_tile(tk);
        let in_pattern: Vec<V2> = lift.iter().map(|&q| flip(q)).collect();
        let (plo, phi) = in_pattern.iter().fold(
            (
                (f32::INFINITY, f32::INFINITY),
                (f32::NEG_INFINITY, f32::NEG_INFINITY),
            ),
            |(lo, hi), q| {
                (
                    (lo.0.min(q.0), lo.1.min(q.1)),
                    (hi.0.max(q.0), hi.1.max(q.1)),
                )
            },
        );
        // No adhesive on the pull tab: the print fades out round the dog-ear.
        let tab_radius = 15.0 * k;
        let corner = (w, 0.0);
        let mut inks: InkRuns = Vec::new();
        let i0 = (plo.0 / tile_w).floor() as i32 - 1;
        let i1 = (phi.0 / tile_w).ceil() as i32 + 1;
        let j0 = (plo.1 / tile_h).floor() as i32 - 1;
        let j1 = (phi.1 / tile_h).ceil() as i32 + 1;
        for i in i0..=i1 {
            for j in j0..=j1 {
                let off = (i as f32 * tile_w, j as f32 * tile_h);
                if off.0 + tile_w * 1.6 < plo.0
                    || off.0 - tile_w * 0.6 > phi.0
                    || off.1 + tile_h * 1.2 < plo.1
                    || off.1 - tile_h * 0.2 > phi.1
                {
                    continue;
                }
                for (line, closed, ink) in &tile {
                    let seal_space: Vec<V2> = line.iter().map(|&q| flip(add(q, off))).collect();
                    for (run, _) in clip_polyline(&seal_space, *closed, &lift) {
                        // Split each run where the tab fade changes step.
                        let mut current: Vec<V2> = Vec::new();
                        let mut current_step = usize::MAX;
                        for pair in run.windows(2) {
                            let m = lerp2(pair[0], pair[1], 0.5);
                            let fade =
                                smoothstep(0.55 * tab_radius, tab_radius, length(sub(m, corner)));
                            let step = if fade < 0.15 {
                                usize::MAX
                            } else if fade < 0.5 {
                                0
                            } else if fade < 0.85 {
                                1
                            } else {
                                2
                            };
                            if step != current_step {
                                if current.len() > 1 && current_step != usize::MAX {
                                    push_ink(
                                        &mut inks,
                                        (*ink, current_step),
                                        std::mem::take(&mut current),
                                    );
                                }
                                current.clear();
                                current.push(pair[0]);
                                current_step = step;
                            }
                            current.push(pair[1]);
                        }
                        if current.len() > 1 && current_step != usize::MAX {
                            push_ink(&mut inks, (*ink, current_step), current);
                        }
                    }
                }
            }
        }
        for ((ink, step), runs) in inks {
            let (width, alpha) = match ink {
                Ink::Letter => (5.2 * tk * 0.15, 0.42),
                Ink::Mark => (0.55 * tk, 0.42),
                Ink::Wave => (0.3 * tk, 0.42 * 0.55),
            };
            let fade = [0.33, 0.66, 1.0][step];
            let runs: Vec<(Vec<V2>, bool)> = runs
                .into_iter()
                .map(|(run, _)| (run.into_iter().map(flap).collect(), false))
                .collect();
            stroke_runs(
                window,
                &runs,
                width * flap_unit,
                true,
                rgb_a(0xb84a40, alpha * fade),
            );
        }

        // The rounded fold: the paper rolls over through a narrow band, shaded where it
        // turns away from the light, then catching it. A slow pull rolls it wide and
        // soft; a quick yank creases it tight.
        let roll = (3.4 * scale * (1.35 - 0.8 * p.fast)).min(f.len * 0.3);
        let roll_stops = [
            (0.0, 0x5b616b, 0.22),
            (0.3, 0xffffff, 0.85),
            (0.65, 0xffffff, 0.25),
            (1.0, 0xffffff, 0.0),
        ];
        for i in 0..6 {
            let (a, b) = (roll * i as f32 / 6.0, roll * (i + 1) as f32 / 6.0);
            let band = clip_polygon(
                &clip_polygon(&lift, |q| depth(q) - a, None),
                |q| b - depth(q),
                None,
            );
            let pts: Vec<V2> = band.iter().map(|&q| flap(q)).collect();
            fill_poly(
                window,
                &pts,
                sample_stops(&roll_stops, (i as f32 + 0.5) / 6.0),
            );
        }
        // The cut edge: the stock's thickness catches a pale rim, then a fine dark outline.
        stroke_runs(
            window,
            &[(flap_poly.clone(), true)],
            0.65 * flap_unit,
            true,
            white(0.9),
        );
        stroke_runs(
            window,
            &[(flap_poly, true)],
            0.45 * flap_unit,
            true,
            black(0.2),
        );

        if crossings.len() >= 2 {
            let (a, b) = (crossings[0], crossings[1]);
            let line = |inset: f32| (map(add(a, mul(f.u, inset))), map(add(b, mul(f.u, inset))));
            let at = unit(f.mid);
            // Strands of glue stretched across the peel line while the adhesive holds.
            if p.glue > 0.02 {
                let strand = (0.5 + 2.1 * p.glue) * scale;
                let (sa, sb) = (
                    add(a, mul(f.u, strand / 2.0)),
                    add(b, mul(f.u, strand / 2.0)),
                );
                let runs: Vec<(Vec<V2>, bool)> = dashes(sa, sb, 0.4 * k, 1.35 * k)
                    .into_iter()
                    .map(|d| (d.into_iter().map(map).collect(), false))
                    .collect();
                stroke_runs(
                    window,
                    &runs,
                    strand * at,
                    false,
                    rgb_a(0x7d7466, 0.1 + 0.4 * p.glue),
                );
            }
            // The crease: a soft band of light where the paper curls, and a crisp line on the fold.
            let glow = line((1.6 - 0.8 * p.fast) * scale);
            let glow_alpha = 0.55 + 0.35 * p.fast;
            stroke_runs(
                window,
                &[(vec![glow.0, glow.1], false)],
                2.4 * at,
                true,
                white(glow_alpha * 0.3),
            );
            stroke_runs(
                window,
                &[(vec![glow.0, glow.1], false)],
                1.2 * at,
                true,
                white(glow_alpha * 0.45),
            );
            let crease = line(0.0);
            stroke_runs(
                window,
                &[(vec![crease.0, crease.1], false)],
                (0.6 + 0.25 * p.fast) * scale * at,
                true,
                white(0.95 * (0.8 + 0.2 * p.fast)),
            );
        }
    }

    // The twinkle at the dog-ear as a fresh seal settles.
    for (glint, (x, y, r)) in p.glints.iter().zip([
        (w - 3.0 * k, 3.5 * k, 5.5 * k),
        (w + 3.0 * k, 10.0 * k, 3.0 * k),
    ]) {
        let Some([scale, rot, opacity]) = *glint else {
            continue;
        };
        if scale <= 0.01 || opacity <= 0.01 {
            continue;
        }
        let c = map((x, y));
        let s = unit((x, y)) * scale;
        let glow = Bounds::centered_at(pt(c), gpui::size(px(r * s), px(r * s)));
        window.paint_drop_shadows(
            glow,
            Corners::all(px(r * s / 2.0)),
            &[
                shadow(0.0, 0.0, 4.0, 0.0, white(0.6 * opacity), false),
                shadow(0.0, 0.0, 10.0, 0.0, rgb_a(0xc8e1ff, 0.45 * opacity), false),
            ],
        );
        fill_poly(window, &star(c, r * s, rot), white(opacity));
    }
}

fn push_ink(inks: &mut InkRuns, key: (Ink, usize), run: Vec<V2>) {
    match inks.iter_mut().find(|(k, _)| *k == key) {
        Some((_, runs)) => runs.push((run, false)),
        None => inks.push((key, vec![(run, false)])),
    }
}

/// `bounds` scaled by `squash` around a point low down (50% 80%), as if the
/// button were pressed into the page.
fn squash_bounds(bounds: Bounds<Pixels>, squash: V2) -> Bounds<Pixels> {
    let (w, h) = (bounds.size.width.as_f32(), bounds.size.height.as_f32());
    let pivot = (w * 0.5, h * 0.8);
    let (nw, nh) = (w * squash.0, h * squash.1);
    Bounds::new(
        point(
            bounds.origin.x + px(pivot.0 * (1.0 - squash.0)),
            bounds.origin.y + px(pivot.1 * (1.0 - squash.1)),
        ),
        gpui::size(px(nw), px(nh)),
    )
}

#[derive(Clone, Copy)]
struct SurfacePaint {
    squash: V2,
    hover: f32,
    press: f32,
    tilt: f32,
    focus_visible: bool,
}

/// The graded black button: a hairline border brightest along the top edge, a
/// soft light from above, and a layered lift that deepens on hover.
fn paint_surface(bounds: Bounds<Pixels>, s: &SurfacePaint, window: &mut Window) {
    let b = squash_bounds(bounds, s.squash);
    let r = RADIUS * s.squash.0.min(s.squash.1);
    let radii = Corners::all(px(r));
    if s.focus_visible {
        paint_focus_ring(b, px(r), rgb_a(0xa1a1a1, 1.0), rgb_a(0x0a0a0a, 1.0), window);
    }
    let hv = s.hover * (1.0 - s.press);
    let pr = s.press;
    let pick = |rest: f32, hover: f32, active: f32| lerp(lerp(rest, hover, hv), active, pr);
    window.paint_drop_shadows(
        b,
        radii,
        &[
            shadow(0.0, 0.0, 0.0, 1.0, black(0.85), false),
            shadow(0.0, pick(1.0, 1.0, 0.0), 1.0, 0.0, black(0.3), false),
            shadow(
                0.0,
                pick(2.0, 3.0, 0.0),
                pick(4.0, 6.0, 0.0),
                pick(-1.0, -1.0, 0.0),
                black(pick(0.25, 0.3, 0.0)),
                false,
            ),
            shadow(
                0.0,
                pick(8.0, 12.0, 0.0),
                pick(16.0, 22.0, 0.0),
                pick(-6.0, -8.0, 0.0),
                black(pick(0.35, 0.5, 0.0)),
                false,
            ),
        ],
    );
    let body = || {
        linear_gradient(
            180.0,
            linear_color_stop(gpui::rgb(0x222224), 0.0),
            linear_color_stop(gpui::rgb(0x111113), 1.0),
        )
    };
    let (w, h) = (b.size.width.as_f32(), b.size.height.as_f32());
    // The light above the button turns a few degrees towards the pointer.
    let angle = gpui_angle(180.0 + s.tilt, w, h);
    window.paint_quad(quad(
        b,
        radii,
        body(),
        px(0.0),
        transparent_black(),
        Default::default(),
    ));
    let hairline = pick(0.8, 1.0, 0.6);
    window.paint_quad(quad(
        b,
        radii,
        linear_gradient(
            angle,
            linear_color_stop(white(0.24 * hairline), 0.0),
            linear_color_stop(white(0.03 * hairline), 1.0),
        ),
        px(0.0),
        transparent_black(),
        Default::default(),
    ));
    let inner = Bounds::new(
        point(b.origin.x + px(1.0), b.origin.y + px(1.0)),
        gpui::size(px((w - 2.0).max(0.0)), px((h - 2.0).max(0.0))),
    );
    let inner_radii = Corners::all(px((r - 1.0).max(0.0)));
    window.paint_quad(quad(
        inner,
        inner_radii,
        body(),
        px(0.0),
        transparent_black(),
        Default::default(),
    ));
    window.paint_quad(quad(
        inner,
        inner_radii,
        linear_gradient(
            180.0,
            linear_color_stop(white(0.07), 0.0),
            linear_color_stop(white(0.0), 0.6),
        ),
        px(0.0),
        transparent_black(),
        Default::default(),
    ));
    // Hover light: a soft wash from the top edge. Pressing pushes the button out of it.
    if hv > 0.001 {
        window.paint_quad(quad(
            inner,
            inner_radii,
            linear_gradient(
                angle,
                linear_color_stop(white(0.085 * hv), 0.0),
                linear_color_stop(white(0.0), 0.72),
            ),
            px(0.0),
            transparent_black(),
            Default::default(),
        ));
    }
    window.paint_inset_shadows(
        b,
        radii,
        &[
            shadow(0.0, 1.0, 0.0, 0.0, white(pick(0.1, 0.14, 0.05)), true),
            shadow(0.0, 1.0, 3.0, 0.0, black(0.35 * pr), true),
        ],
    );
}

#[derive(Clone)]
struct ContentPaint {
    label: SharedString,
    icon_color: Hsla,
    lid: f32,
    icon: [f32; 5],
    label_anim: [f32; 4],
    squash: V2,
}

/// The dustbin and the action label.
fn paint_content(bounds: Bounds<Pixels>, c: &ContentPaint, window: &mut Window) {
    let (bw, bh) = (bounds.size.width.as_f32(), bounds.size.height.as_f32());
    let origin = (bounds.origin.x.as_f32(), bounds.origin.y.as_f32());
    let (sq, pivot) = (c.squash, (bw * 0.5, bh * 0.8));
    let map = move |p: V2| {
        (
            origin.0 + pivot.0 + (p.0 - pivot.0) * sq.0,
            origin.1 + pivot.1 + (p.1 - pivot.1) * sq.1,
        )
    };
    let zoom = (sq.0 * sq.1).sqrt();
    let mut font = window.text_style().font();
    font.weight = FontWeight::MEDIUM;
    let line = shape(window, c.label.clone(), font, LABEL_SIZE);
    let total = ICON + GAP + line.width.as_f32();
    let x0 = bw / 2.0 - total / 2.0;
    let cy = bh / 2.0;

    // The bin, transformed about its bottom centre.
    let (bx, by) = (x0, cy - ICON / 2.0);
    let u = ICON / 24.0;
    let [tx, ty, sx, sy, rot] = c.icon;
    let o = (bx + ICON / 2.0, by + ICON);
    let (sin, cos) = rot.to_radians().sin_cos();
    let icon_map = |p: V2| {
        let q = (bx + p.0 * u, by + p.1 * u);
        let d = ((q.0 - o.0) * sx, (q.1 - o.1) * sy);
        map((
            o.0 + d.0 * cos - d.1 * sin + tx,
            o.1 + d.0 * sin + d.1 * cos + ty,
        ))
    };
    let stroke = 2.0 * u * (sx * sy).abs().sqrt() * zoom;
    if let Some(path) = svg_fill(BIN_BODY, &icon_map) {
        window.paint_path(path, c.icon_color.opacity(0.28));
    }
    if let Some(path) = svg_stroke(BIN_BODY, stroke, &icon_map) {
        window.paint_path(path, c.icon_color);
    }
    // The lid, hinged at its right end: it opens on hover and slams shut on press.
    let (ls, lc) = (14.0 * c.lid).to_radians().sin_cos();
    let lid_map = |p: V2| {
        let d = (p.0 - 20.0, p.1 - 6.0);
        icon_map((
            20.0 + d.0 * lc - d.1 * ls,
            6.0 + d.0 * ls + d.1 * lc - c.lid,
        ))
    };
    if let Some(path) = svg_stroke(BIN_LID, stroke, &lid_map) {
        window.paint_path(path, c.icon_color);
    }

    // The label, transformed about its left edge, with a dark letterpress shadow.
    let left = x0 + ICON + GAP;
    let [ltx, lty, lsx, lscale] = c.label_anim;
    let label_map = |p: V2| {
        map((
            left + ltx + (p.0 - left) * lsx * lscale,
            cy + lty + (p.1 - cy) * lscale,
        ))
    };
    let shadow_map = |p: V2| label_map((p.0, p.1 + 1.0));
    paint_line(
        window,
        &line,
        LABEL_SIZE,
        0.0,
        (left, cy),
        black(0.45),
        &shadow_map,
        lscale * zoom,
    );
    paint_line(
        window,
        &line,
        LABEL_SIZE,
        0.0,
        (left, cy),
        rgb_a(0xf5f5f5, 1.0),
        &label_map,
        lscale * zoom,
    );
}

#[derive(Clone, Copy)]
struct OverlayPaint {
    squash: V2,
    live_glare: Option<(f32, f32)>,
    land: Option<[f32; 5]>,
}

/// The shadow a fresh seal casts as it lands, and the light that runs across
/// the button when it comes alive.
fn paint_overlay(bounds: Bounds<Pixels>, o: &OverlayPaint, window: &mut Window) {
    let (bw, bh) = (bounds.size.width.as_f32(), bounds.size.height.as_f32());
    let origin = (bounds.origin.x.as_f32(), bounds.origin.y.as_f32());
    let (sq, pivot) = (o.squash, (bw * 0.5, bh * 0.8));
    let map = move |p: V2| {
        (
            origin.0 + pivot.0 + (p.0 - pivot.0) * sq.0,
            origin.1 + pivot.1 + (p.1 - pivot.1) * sq.1,
        )
    };
    if let Some([dx, dy, scale, blur, opacity]) = o.land {
        let anchor = (INSET, bh / 2.0);
        let at = |p: V2| map(add(add(anchor, mul(sub(p, anchor), scale)), (dx, dy)));
        let (a, b) = (at((INSET, INSET)), at((bw - INSET, bh - INSET)));
        window.paint_drop_shadows(
            Bounds::new(pt(a), gpui::size(px(b.0 - a.0), px(b.1 - a.1))),
            Corners::all(px(10.5 * scale)),
            &[BoxShadow {
                color: black(opacity),
                offset: point(px(0.0), px(0.0)),
                blur_radius: px(blur),
                spread_radius: px(0.0),
                inset: false,
            }],
        );
    }
    if let Some((frac, opacity)) = o.live_glare {
        let band = bw / 3.0;
        let tx = frac * band;
        let skew = 18.0_f32.to_radians().tan();
        let across = |p: V2| p.0 - tx + skew * (p.1 - bh / 2.0);
        let shape = rounded_rect((0.0, 0.0), bw, bh, RADIUS, 6);
        let stops = [
            (0.0, 0xffffff, 0.0),
            (0.5, 0xffffff, 0.2),
            (1.0, 0xffffff, 0.0),
        ];
        const BANDS: usize = 8;
        for i in 0..BANDS {
            let (a, b) = (
                band * i as f32 / BANDS as f32,
                band * (i + 1) as f32 / BANDS as f32,
            );
            let slice = clip_polygon(
                &clip_polygon(&shape, |p| across(p) - a, None),
                |p| b - across(p),
                None,
            );
            let pts: Vec<V2> = slice.into_iter().map(map).collect();
            let color = sample_stops(&stops, (i as f32 + 0.5) / BANDS as f32);
            fill_poly(window, &pts, color.opacity(opacity));
        }
    }
}

// ---------------------------------------------------------------------------
// Element
// ---------------------------------------------------------------------------

impl RenderOnce for TamperSealButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let serial = self.serial;
        let state = window.use_keyed_state(
            self.id.clone(),
            cx,
            move |_, cx: &mut Context<SealState>| {
                SealState::new(serial, cx.focus_handle().tab_stop(true))
            },
        );
        let now = Instant::now();
        let handle = window.window_handle();
        let disabled = self.disabled;
        let focus_visible = {
            let s = state.read(cx);
            (s.focus_visible || window.last_input_was_keyboard()) && s.focus.is_focused(window)
        };
        let seal_label = self.seal_label.clone();
        let serial_font = self.serial_font.clone();
        let frame = state.update(cx, |s, cx| {
            s.disabled = disabled;
            s.tear_threshold = self.tear_threshold.clamp(0.0, 1.0);
            s.reseal_after = self.reseal_after;
            s.on_seal_break = self.on_seal_break.clone();
            s.on_click = self.on_click.clone();
            if disabled {
                // Disabled mid-peel: the pull stops there and the seal lays back down.
                s.cancel_peel();
                s.pressed = false;
            }
            // Keyboard focus lifts the corner as a hover does; a focus from a click doesn't.
            let lift = focus_visible && !disabled;
            if lift != s.focus_lift {
                s.focus_lift = lift;
                if s.phase == Phase::Sealed {
                    let target = s.rest_target();
                    s.spring_to(target, false);
                    if lift {
                        s.sweep_glare(0.0, 0.75, SWEEP);
                    }
                }
            }
            s.advance(now, handle, cx);
            s.frame(now, focus_visible, seal_label, serial_font)
        });
        if frame.animating {
            window.request_animation_frame();
        }
        let (focus, bounds_cell) = {
            let s = state.read(cx);
            (s.focus.clone(), s.bounds.clone())
        };

        let live = frame.phase == Phase::Armed && !disabled;
        let seal_visible = matches!(frame.phase, Phase::Sealed | Phase::Peeling | Phase::Tearing);
        let grabbing = frame.grabbing;
        let surface = SurfacePaint {
            squash: frame.squash,
            hover: frame.hover,
            press: frame.press_live,
            tilt: frame.tilt,
            focus_visible,
        };
        let content = ContentPaint {
            label: self.label.clone(),
            icon_color: mix(
                gpui::rgb(0xd4d4d4).into(),
                gpui::rgb(0xfca5a5).into(),
                frame.red,
            ),
            lid: frame.lid,
            icon: frame.icon,
            label_anim: frame.label,
            squash: frame.squash,
        };
        let overlay = OverlayPaint {
            squash: frame.squash,
            live_glare: frame.live_glare,
            land: frame.land,
        };

        let drag_state = state.clone();
        let mut button = div()
            .id(self.id.clone())
            .relative()
            .flex()
            .flex_none()
            .h(px(HEIGHT))
            .min_w(px(MIN_WIDTH))
            .px(px(PADDING_X))
            .items_center()
            .justify_center()
            .whitespace_nowrap()
            .text_size(px(LABEL_SIZE))
            .font_weight(FontWeight::MEDIUM)
            .left(px(frame.offset.0))
            .top(px(frame.offset.1))
            .when(disabled, |el| el.opacity(0.5).cursor_not_allowed())
            .child(
                canvas(
                    move |bounds, _, _| bounds_cell.set(Some(bounds)),
                    move |bounds, _, window, _| {
                        paint_surface(bounds, &surface, window);
                        if !grabbing {
                            return;
                        }
                        // Follow the pull anywhere in the window (pointer capture).
                        let moved = drag_state.clone();
                        window.on_mouse_event(move |e: &MouseMoveEvent, phase, window, cx| {
                            if phase != DispatchPhase::Bubble {
                                return;
                            }
                            let handle = window.window_handle();
                            moved.update(cx, |s, cx| {
                                if e.pressed_button == Some(MouseButton::Left) {
                                    s.drag_to(e.position);
                                } else {
                                    s.end_drag(handle, cx);
                                }
                                cx.notify();
                            });
                        });
                        let released = drag_state.clone();
                        window.on_mouse_event(move |e: &MouseUpEvent, phase, window, cx| {
                            if phase != DispatchPhase::Bubble || e.button != MouseButton::Left {
                                return;
                            }
                            let handle = window.window_handle();
                            released.update(cx, |s, cx| {
                                s.end_drag(handle, cx);
                                cx.notify();
                            });
                        });
                    },
                )
                .absolute()
                .top_0()
                .left_0()
                .size_full(),
            )
            // Sizes the button to its content; the content itself is painted below.
            .child(
                div()
                    .invisible()
                    .flex()
                    .items_center()
                    .gap(px(GAP))
                    .child(div().flex_none().size(px(ICON)))
                    .child(self.label.clone()),
            )
            // Dormant under the seal, awake once it is torn off.
            .child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full()
                    .opacity(frame.content)
                    .child(
                        canvas(
                            |_, _, _| {},
                            move |bounds, _, window, _| paint_content(bounds, &content, window),
                        )
                        .size_full(),
                    ),
            )
            .child(
                canvas(
                    |_, _, _| {},
                    move |bounds, _, window, _| paint_overlay(bounds, &overlay, window),
                )
                .absolute()
                .top_0()
                .left_0()
                .size_full(),
            )
            .when_some(frame.seal, |el, seal| {
                el.child(
                    div()
                        .absolute()
                        .top_0()
                        .left_0()
                        .size_full()
                        .opacity(frame.seal_opacity)
                        .child(
                            canvas(
                                |_, _, _| {},
                                move |bounds, _, window, _| paint_seal(bounds, &seal, window),
                            )
                            .size_full(),
                        ),
                )
            });

        // The grab handle: the dog-eared corner.
        if seal_visible && !disabled {
            let tab_hover = state.clone();
            let tab_down = state.clone();
            let tab_focus = focus.clone();
            button = button.child(
                div()
                    .id("seal-tab")
                    .absolute()
                    .top(px(-TAB_OVERHANG))
                    .right(px(-TAB_OVERHANG))
                    .size(px(TAB))
                    .cursor(if grabbing {
                        CursorStyle::ClosedHand
                    } else {
                        CursorStyle::OpenHand
                    })
                    .on_hover(move |hovered, _, cx| {
                        tab_hover.update(cx, |s, cx| {
                            s.set_over_tab(*hovered);
                            cx.notify();
                        });
                    })
                    .on_mouse_down(MouseButton::Left, move |e, window, cx| {
                        cx.stop_propagation();
                        window.focus(&tab_focus, cx);
                        tab_down.update(cx, |s, cx| {
                            s.focus_visible = false;
                            if s.start_peel(e.position) {
                                cx.notify();
                            }
                        });
                    }),
            );
        }

        if disabled {
            return button;
        }

        let hover = state.clone();
        let moved = state.clone();
        let down = state.clone();
        let up = state.clone();
        let up_out = state.clone();
        let keys = state.clone();
        let click = state.clone();
        let focus_for_down = focus.clone();
        button
            .track_focus(&focus)
            .cursor(if live {
                CursorStyle::PointingHand
            } else {
                CursorStyle::Arrow
            })
            .on_hover(move |hovered, _, cx| {
                hover.update(cx, |s, cx| {
                    s.set_hovered(*hovered);
                    cx.notify();
                });
            })
            .on_mouse_move(move |e: &MouseMoveEvent, _, cx| {
                moved.update(cx, |s, cx| {
                    if s.phase != Phase::Armed || !s.hovered {
                        return;
                    }
                    let Some(b) = s.bounds.get() else {
                        return;
                    };
                    let width = b.size.width.as_f32().max(1.0);
                    let across =
                        ((e.position.x - b.origin.x).as_f32() / width * 2.0 - 1.0).clamp(-1.0, 1.0);
                    let tilt = across * LIGHT_TILT;
                    if s.tilt_snap {
                        // The light fades in already turned towards the pointer.
                        s.tilt = Spring::new(tilt, TILT);
                        s.tilt_snap = false;
                    } else {
                        s.tilt.set_target(tilt);
                    }
                    cx.notify();
                });
            })
            .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                window.focus(&focus_for_down, cx);
                down.update(cx, |s, cx| {
                    s.focus_visible = false;
                    s.suppress_click = false;
                    if matches!(s.phase, Phase::Sealed | Phase::Armed) {
                        s.pressed = true;
                        s.press_live = s.phase == Phase::Armed;
                    }
                    cx.notify();
                });
            })
            .on_mouse_up(MouseButton::Left, move |_, _, cx| {
                up.update(cx, |s, cx| {
                    s.pressed = false;
                    cx.notify();
                });
            })
            .on_mouse_up_out(MouseButton::Left, move |_, _, cx| {
                up_out.update(cx, |s, cx| {
                    s.pressed = false;
                    cx.notify();
                });
            })
            .on_key_down(move |e: &KeyDownEvent, _, cx| {
                let key = e.keystroke.key.as_str();
                if key == "escape" {
                    // Escape mid-peel calls it off: the label settles back down.
                    let cancelled = keys.update(cx, |s, cx| {
                        let peeling = s.phase == Phase::Peeling;
                        s.cancel_peel();
                        cx.notify();
                        peeling
                    });
                    if cancelled {
                        cx.stop_propagation();
                    }
                } else if is_activation_key(key) {
                    keys.update(cx, |s, _| s.focus_visible = true);
                }
            })
            .on_click(move |e, window, cx| {
                let handle = window.window_handle();
                let fired = click.update(cx, |s, cx| {
                    s.pressed = false;
                    if s.suppress_click && !e.is_keyboard() {
                        // The release that ends a peel is not a press.
                        s.suppress_click = false;
                        return None;
                    }
                    let fired = match s.phase {
                        Phase::Armed => s.fire(cx),
                        // From the keyboard, Enter or Space peels the seal off;
                        // a plain click only tugs at the tab to show where to grab.
                        Phase::Sealed if e.is_keyboard() => {
                            s.tear_off(handle, cx);
                            None
                        }
                        Phase::Sealed => {
                            s.tug();
                            None
                        }
                        _ => None,
                    };
                    cx.notify();
                    fired
                });
                if let Some(handler) = fired {
                    handler(e, window, cx);
                }
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const W: f32 = 250.0;
    const H: f32 = 42.0;

    #[test]
    fn fold_mirrors_the_corner_onto_the_pull() {
        let q = (-20.0, 15.0);
        let fold = Fold::new(q, W).unwrap();
        let tip = fold.reflect((W, 0.0));
        assert!((tip.0 - (W + q.0)).abs() < 1e-3 && (tip.1 - q.1).abs() < 1e-3);
        assert!(
            fold.side((W, 0.0)) < 0.0,
            "the corner is on the lifted side"
        );
        assert!(fold.side((0.0, H)) > 0.0, "the far corner stays stuck");
        assert!(Fold::new((0.0, 0.0), W).is_none());
        // Pushing the corner outwards is clamped back to flat.
        assert!(Fold::new((5.0, -5.0), W).is_none());
    }

    #[test]
    fn lifted_share_grows_with_the_pull() {
        let k = H / DESIGN_HEIGHT;
        let rest = lifted_share(mul(REST, k), W, H);
        let pinch = lifted_share(mul(PINCH, k), W, H);
        let far = lifted_share((-200.0, 60.0), W, H);
        assert!(rest > 0.0 && rest < 0.02, "rest lifts a sliver, got {rest}");
        assert!(pinch > rest);
        assert!(far > 0.4, "a long pull lifts most of it, got {far}");
        assert!(far <= 1.0);
    }

    #[test]
    fn clipping_keeps_the_inside() {
        let square = [(0.0, 0.0), (10.0, 0.0), (10.0, 10.0), (0.0, 10.0)];
        let runs = clip_polyline(&[(-5.0, 5.0), (15.0, 5.0)], false, &square);
        assert_eq!(runs.len(), 1);
        let run = &runs[0].0;
        assert!((run[0].0 - 0.0).abs() < 1e-4 && (run[1].0 - 10.0).abs() < 1e-4);
        assert!(clip_polyline(&[(20.0, 0.0), (30.0, 5.0)], false, &square).is_empty());
        let inside = clip_polyline(&[(1.0, 1.0), (9.0, 1.0), (5.0, 9.0)], true, &square);
        assert_eq!(inside.len(), 1);
        assert!(inside[0].1, "a fully inside loop stays closed");
        let half = clip_polygon(&square, |p| 5.0 - p.0, None);
        assert!((signed_area(&half).abs() - 50.0).abs() < 1e-3);
    }

    #[test]
    fn icon_paths_parse() {
        let lock = svg_polylines(LOCK_BODY);
        assert_eq!(lock.len(), 1);
        assert!(lock[0].1 && lock[0].0.len() > 20);
        let lines = svg_polylines(LOCK_LINES);
        assert_eq!(lines.len(), 4, "stem, keyhole, top edge and body outline");
        let lid = svg_polylines(BIN_LID);
        assert_eq!(lid.len(), 2);
        // The lid's hinge (its right end) sits at (20, 6).
        assert_eq!(*lid[1].0.last().unwrap(), (20.0, 6.0));
        for (x, y) in svg_polylines(BIN_BODY).into_iter().flat_map(|(p, _)| p) {
            assert!((0.0..=24.0).contains(&x) && (0.0..=24.0).contains(&y));
        }
        // The open shackle rises by SHACKLE_RISE above its closed top (y = 3).
        let top = |rise: f32| {
            svg_polylines(&shackle(rise))
                .into_iter()
                .flat_map(|(p, _)| p)
                .fold(f32::INFINITY, |m, p| m.min(p.1))
        };
        assert!((top(0.0) - 3.0).abs() < 0.05);
        assert!((top(SHACKLE_RISE) - (3.0 - SHACKLE_RISE)).abs() < 0.05);
    }

    #[test]
    fn tweens_land_on_their_target() {
        let target = (-13.0, 11.0);
        let mut tween = Tween::new((-8.0, 7.0), target, spring(BOUNCY), Then::Stay);
        let mut now = Instant::now();
        let mut q = (0.0, 0.0);
        for _ in 0..400 {
            now += Duration::from_millis(16);
            let (next, done) = tween.sample(now);
            q = next;
            assert!(q.0 <= 0.0 && q.1 >= 0.0, "the corner never swings outwards");
            if done {
                break;
            }
        }
        assert!(length(sub(q, target)) < 0.05, "ended at {q:?}");
    }

    #[test]
    fn keyframes_apply_their_easing() {
        let frames = [(0.0, [0.0], Easing::EASE_OUT), (1.0, [10.0], L)];
        assert!(
            kf(0.5, &frames)[0] > 5.0,
            "ease-out is past halfway at half time"
        );
        assert_eq!(kf(2.0, &frames)[0], 10.0);
    }
}
