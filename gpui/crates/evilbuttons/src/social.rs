//! Shared by the painted buttons (Like, Send, Mimic, Voodoo, …): CSS-like
//! transforms for shapes and icons, rolling digits, and the halves of a two-sided
//! pill. They are painted on a canvas because GPUI can't rotate or
//! scale elements. Text only moves here; [`crate::letters`] can turn it.

use gpui::{
    App, Bounds, ContentMask, Corners, Div, ElementId, FocusHandle, Font, FontFeatures, FontWeight,
    Hsla, InteractiveElement, ParentElement, PathBuilder, PathStyle, Pixels, Rgba, Role,
    ShapedLine, SharedString, Stateful, StatefulInteractiveElement, Styled, Window, canvas, div,
    linear_color_stop, linear_gradient, point, prelude::FluentBuilder, px, quad, size,
    transparent_black,
};
use lyon::tessellation::{FillOptions, FillRule};
use std::sync::Arc;

use crate::interaction::Pressable;
use crate::motion::{Duration, Easing, Instant, Spring, SpringConfig, Transition};
use crate::star_thief::{rounded_outline, shape};
use crate::surface::{PressFrame, ms, page_background, page_is_dark, rgb_a};
use crate::tamper_seal::{clip_polygon, stroke_runs, svg_polylines};

pub(crate) type V2 = (f32, f32);
/// Outlines and whether each one closes.
pub(crate) type Runs = Vec<(Vec<V2>, bool)>;

/// Every one of these buttons is `h-9` tall, with fully rounded ends.
pub(crate) const HEIGHT: f32 = 36.0;
pub(crate) const RADIUS: f32 = HEIGHT / 2.0;
/// `text-sm`.
pub(crate) const TEXT: f32 = 14.0;
pub(crate) const LINE: f32 = 20.0;

// ---------------------------------------------------------------------------
// Transforms
// ---------------------------------------------------------------------------

/// A 2D transform, like CSS `matrix(a, b, c, d, e, f)`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Affine([f32; 6]);

impl Affine {
    pub const IDENTITY: Self = Self([1.0, 0.0, 0.0, 1.0, 0.0, 0.0]);

    pub fn matrix(values: [f32; 6]) -> Self {
        Self(values)
    }

    /// The transform without its movement: `[a, b, c, d]`.
    pub fn linear(&self) -> [f32; 4] {
        let Self([a, b, c, d, _, _]) = *self;
        [a, b, c, d]
    }

    pub fn translate(x: f32, y: f32) -> Self {
        Self([1.0, 0.0, 0.0, 1.0, x, y])
    }

    pub fn scale(x: f32, y: f32) -> Self {
        Self([x, 0.0, 0.0, y, 0.0, 0.0])
    }

    pub fn rotate(degrees: f32) -> Self {
        let (sin, cos) = degrees.to_radians().sin_cos();
        Self([cos, sin, -sin, cos, 0.0, 0.0])
    }

    /// `self` applied after `inner`, in the order CSS lists transforms.
    pub fn then(self, inner: Self) -> Self {
        let (Self([a, b, c, d, e, f]), Self([ia, ib, ic, id, ie, i_f])) = (self, inner);
        Self([
            a * ia + c * ib,
            b * ia + d * ib,
            a * ic + c * id,
            b * ic + d * id,
            a * ie + c * i_f + e,
            b * ie + d * i_f + f,
        ])
    }

    /// `self` with `transform-origin: x y`.
    pub fn about(self, (x, y): V2) -> Self {
        Self::translate(x, y)
            .then(self)
            .then(Self::translate(-x, -y))
    }

    /// Maps a `grid`-unit icon onto a box of `side` pixels at `(x, y)`.
    pub fn icon((x, y): V2, side: f32, grid: f32) -> Self {
        Self::translate(x, y).then(Self::scale(side / grid, side / grid))
    }

    pub fn apply(&self, (x, y): V2) -> V2 {
        let Self([a, b, c, d, e, f]) = *self;
        (a * x + c * y + e, b * x + d * y + f)
    }

    /// How much lengths grow, on average.
    pub fn factor(&self) -> f32 {
        let Self([a, b, c, d, _, _]) = *self;
        (a * d - b * c).abs().sqrt()
    }

    /// Whether boxes stay upright (no turn).
    fn is_upright(&self) -> bool {
        self.0[1].abs() < 1e-5 && self.0[2].abs() < 1e-5
    }

    /// How much the longer axis grows.
    pub fn stretch(&self) -> f32 {
        let [a, b, c, d] = self.linear();
        a.hypot(b).max(c.hypot(d))
    }

    /// Whether it only moves and scales evenly, which glyphs can do.
    pub fn is_plain(&self) -> bool {
        self.is_upright() && self.0[0] > 0.0 && (self.0[0] - self.0[3]).abs() < 1e-4
    }

    /// Where the box at `(x, y)` lands. Only meaningful while upright.
    pub fn bounds(&self, (x, y): V2, (w, h): V2) -> Bounds<Pixels> {
        let (a, b) = (self.apply((x, y)), self.apply((x + w, y + h)));
        Bounds::from_corners(point(px(a.0), px(a.1)), point(px(b.0), px(b.1)))
    }
}

pub(crate) fn svg(d: &str) -> Runs {
    svg_polylines(d)
}

fn mapped<'a>(runs: &'a Runs, at: &'a Affine) -> impl Iterator<Item = (Vec<V2>, bool)> + 'a {
    runs.iter()
        .map(|(run, closed)| (run.iter().map(|&p| at.apply(p)).collect(), *closed))
}

// ---------------------------------------------------------------------------
// Painting
// ---------------------------------------------------------------------------

/// Fills outlines given in window coordinates.
pub(crate) fn fill_polygons(
    polygons: impl IntoIterator<Item = Vec<V2>>,
    color: impl Into<gpui::Background>,
    window: &mut Window,
) {
    let mut builder = PathBuilder::fill().with_style(PathStyle::Fill(
        FillOptions::default().with_fill_rule(FillRule::NonZero),
    ));
    let mut any = false;
    for polygon in polygons {
        if polygon.len() >= 3 {
            let points: Vec<_> = polygon.iter().map(|p| point(px(p.0), px(p.1))).collect();
            builder.add_polygon(&points, true);
            any = true;
        }
    }
    if any && let Ok(path) = builder.build() {
        window.paint_path(path, color);
    }
}

pub(crate) fn fill_icon(runs: &Runs, at: Affine, color: Hsla, window: &mut Window) {
    if color.a > 0.002 && at.factor() > 0.002 {
        fill_polygons(mapped(runs, &at).map(|(run, _)| run), color, window);
    }
}

/// Strokes an icon with round caps. `width` is in icon units.
pub(crate) fn stroke_icon(runs: &Runs, at: Affine, width: f32, color: Hsla, window: &mut Window) {
    let width = width * at.factor();
    if color.a > 0.002 && width > 0.002 {
        let runs: Runs = mapped(runs, &at).collect();
        stroke_runs(window, &runs, width, true, color);
    }
}

/// A closed icon filled and stroked in one go, so a see-through colour stays
/// even where the two overlap.
pub(crate) fn fill_icon_with_edge(
    runs: &Runs,
    at: Affine,
    width: f32,
    color: Hsla,
    window: &mut Window,
) {
    if color.a <= 0.002 {
        return;
    }
    let r = width * at.factor() / 2.0;
    let pieces = mapped(runs, &at).flat_map(|(run, closed)| {
        let mut pieces = capsules(&run, closed, r);
        pieces.push(clockwise(run));
        pieces
    });
    fill_polygons(pieces, color, window);
}

/// Like [`stroke_icon`], cut off outside the convex `hull` (window coordinates),
/// for icons inside an `overflow: hidden` pill.
pub(crate) fn stroke_icon_clipped(
    runs: &Runs,
    at: Affine,
    width: f32,
    hull: &[V2],
    color: Hsla,
    window: &mut Window,
) {
    let r = width * at.factor() / 2.0;
    let pieces = mapped(runs, &at)
        .flat_map(|(run, closed)| capsules(&run, closed, r))
        .map(|piece| clip_convex(&piece, hull));
    fill_polygons(pieces, color, window);
}

/// Every segment of a line as a capsule: both ends rounded, so they join up.
fn capsules(run: &[V2], closed: bool, r: f32) -> Vec<Vec<V2>> {
    const CAP: usize = 6;
    let count = if closed { run.len() } else { run.len() - 1 };
    (0..count)
        .map(|i| {
            let (a, b) = (run[i], run[(i + 1) % run.len()]);
            let along = (b.1 - a.1).atan2(b.0 - a.0);
            let cap = |center: V2, from: f32| {
                (0..=CAP).map(move |s| {
                    let t = from + std::f32::consts::PI * s as f32 / CAP as f32;
                    (center.0 + r * t.cos(), center.1 + r * t.sin())
                })
            };
            let half_turn = std::f32::consts::FRAC_PI_2;
            cap(b, along - half_turn)
                .chain(cap(a, along + half_turn))
                .collect()
        })
        .collect()
}

fn signed_area(run: &[V2]) -> f32 {
    let next = run.iter().cycle().skip(1);
    run.iter()
        .zip(next)
        .map(|(a, b)| a.0 * b.1 - b.0 * a.1)
        .sum()
}

/// The way the capsules wind, so overlaps add up instead of cancelling out.
fn clockwise(mut run: Vec<V2>) -> Vec<V2> {
    if signed_area(&run) < 0.0 {
        run.reverse();
    }
    run
}

/// Closed outlines moved outwards by `distance`, for a border around a shape.
pub(crate) fn grown(runs: &Runs, distance: f32) -> Runs {
    let grow = |run: &Vec<V2>| {
        let mut run = clockwise(run.clone());
        let same = |a: V2, b: V2| (a.0 - b.0).hypot(a.1 - b.1) < 1e-3;
        run.dedup_by(|a, b| same(*a, *b));
        // Icons often repeat their first point to close.
        while run.len() > 1 && same(run[0], run[run.len() - 1]) {
            run.pop();
        }
        let n = run.len();
        let normal = |a: V2, b: V2| {
            let (x, y) = (b.0 - a.0, b.1 - a.1);
            let length = x.hypot(y).max(1e-6);
            (y / length, -x / length)
        };
        let outline = (0..n).map(|i| {
            let (before, p, after) = (run[(i + n - 1) % n], run[i], run[(i + 1) % n]);
            let (a, b) = (normal(before, p), normal(p, after));
            let (x, y) = (a.0 + b.0, a.1 + b.1);
            // Along the bisector, further out where the corner is sharper.
            let reach = 2.0 * distance / (x * x + y * y).max(0.5);
            (p.0 + x * reach, p.1 + y * reach)
        });
        (outline.collect(), true)
    };
    runs.iter().map(|(run, _)| grow(run)).collect()
}

/// The part of `polygon` inside the convex, clockwise `hull`.
pub(crate) fn clip_convex(polygon: &[V2], hull: &[V2]) -> Vec<V2> {
    let mut out = polygon.to_vec();
    for (i, &a) in hull.iter().enumerate() {
        let b = hull[(i + 1) % hull.len()];
        let inside = |p: V2| (b.0 - a.0) * (p.1 - a.1) - (b.1 - a.1) * (p.0 - a.0);
        if out.iter().any(|&p| inside(p) < 0.0) {
            out = clip_polygon(&out, inside, None);
        }
    }
    out
}

/// A rounded rectangle at `(x, y)`, filled under any transform.
pub(crate) fn fill_rounded(
    (x, y): V2,
    (w, h): V2,
    radius: f32,
    color: impl Into<gpui::Background>,
    at: Affine,
    window: &mut Window,
) {
    let outline = rounded_outline(w, h, radius.min(w / 2.0).min(h / 2.0));
    let outline = outline.into_iter().map(|p| at.apply((x + p.0, y + p.1)));
    fill_polygons([outline.collect()], color, window);
}

/// The graded surface of a `width`-wide button, turned and stretched. `rows`
/// keeps only the part between two heights.
pub(crate) fn paint_turned_face(
    width: f32,
    radius: f32,
    face: &PressFrame,
    at: Affine,
    rows: Option<V2>,
    window: &mut Window,
) {
    let (top, bottom) = face.face();
    let (y0, y1) = rows.unwrap_or((-1.0, HEIGHT + 1.0));
    let cut = |outline: Vec<V2>| {
        let outline = clip_polygon(&outline, |p| p.1 - y0, None);
        let outline = clip_polygon(&outline, |p| y1 - p.1, None);
        outline.into_iter().map(|p| at.apply(p)).collect::<Vec<_>>()
    };
    let edge = rounded_outline(width + 2.0, HEIGHT + 2.0, radius + 1.0);
    let edge = cut(edge.into_iter().map(|p| (p.0 - 1.0, p.1 - 1.0)).collect());
    fill_polygons([edge], face.hairline(), window);
    // The gradient spans what is left of the face.
    let shade = |y: f32| mix(top, bottom, y / HEIGHT);
    let [_, _, c, d] = at.linear();
    let gradient = linear_gradient(
        (-c).atan2(d).to_degrees() + 180.0,
        linear_color_stop(shade(y0), 0.0),
        linear_color_stop(shade(y1), 1.0),
    );
    let face = cut(rounded_outline(width, HEIGHT, radius));
    fill_polygons([face], gradient, window);
}

/// A disc, wherever `at` puts it.
pub(crate) fn fill_disc(center: V2, radius: f32, color: Hsla, at: Affine, window: &mut Window) {
    let (radius, (x, y)) = (radius * at.factor(), at.apply(center));
    if radius < 0.02 || color.a <= 0.002 {
        return;
    }
    window.paint_quad(quad(
        Bounds {
            origin: point(px(x - radius), px(y - radius)),
            size: size(px(radius * 2.0), px(radius * 2.0)),
        },
        px(radius),
        color,
        px(0.0),
        transparent_black(),
        Default::default(),
    ));
}

/// A pill's outline, clockwise from the top right.
pub(crate) fn pill_outline(width: f32, at: Affine) -> Vec<V2> {
    rounded_outline(width, HEIGHT, RADIUS)
        .into_iter()
        .map(|p| at.apply(p))
        .collect()
}

/// Paints the slice of a `width`-wide pill between `x0` and `x1`.
pub(crate) fn paint_pill(width: f32, (x0, x1): V2, at: Affine, color: Hsla, window: &mut Window) {
    if color.a <= 0.002 {
        return;
    }
    if at.is_upright() {
        let round = |on: bool| px(if on { RADIUS * at.factor() } else { 0.0 });
        let (left, right) = (round(x0 <= 0.0), round(x1 >= width));
        window.paint_quad(quad(
            at.bounds((x0, 0.0), (x1 - x0, HEIGHT)),
            Corners {
                top_left: left,
                bottom_left: left,
                top_right: right,
                bottom_right: right,
            },
            color,
            px(0.0),
            transparent_black(),
            Default::default(),
        ));
        return;
    }
    let mut outline = pill_outline(width, Affine::IDENTITY);
    if x0 > 0.0 {
        outline = clip_polygon(&outline, |p| p.0 - x0, None);
    }
    if x1 < width {
        outline = clip_polygon(&outline, |p| x1 - p.0, None);
    }
    fill_polygons(
        [outline.into_iter().map(|p| at.apply(p)).collect()],
        color,
        window,
    );
}

/// A soft-edged band clipped to `hull`: `stops` are `(x, colour)` across the
/// window, painted as one linear gradient per pair.
pub(crate) fn paint_band(stops: &[(f32, Hsla)], hull: &[V2], window: &mut Window) {
    let snap = window.scale_factor();
    for pair in stops.windows(2) {
        // Whole device pixels, so neighbours meet without a seam.
        let (x0, x1) = (
            (pair[0].0 * snap).round() / snap,
            (pair[1].0 * snap).round() / snap,
        );
        let slice = clip_polygon(hull, |p| p.0 - x0, None);
        let slice = clip_polygon(&slice, |p| x1 - p.0, None);
        let (lo, hi) = slice.iter().fold((f32::MAX, f32::MIN), |(lo, hi), p| {
            (lo.min(p.0), hi.max(p.0))
        });
        if hi - lo < 0.01 {
            continue;
        }
        // The gradient spans the slice's own bounds, which the pill may have cut.
        let color = |x: f32| mix(pair[0].1, pair[1].1, (x - x0) / (x1 - x0));
        let gradient = linear_gradient(
            90.0,
            linear_color_stop(color(lo), 0.0),
            linear_color_stop(color(hi), 1.0),
        );
        fill_polygons([slice], gradient, window);
    }
}

pub(crate) fn mix(a: Hsla, b: Hsla, t: f32) -> Hsla {
    let t = t.clamp(0.0, 1.0);
    let (a, b) = (Rgba::from(a), Rgba::from(b));
    let l = |x: f32, y: f32| x + (y - x) * t;
    Rgba {
        r: l(a.r, b.r),
        g: l(a.g, b.g),
        b: l(a.b, b.b),
        a: l(a.a, b.a),
    }
    .into()
}

/// CSS `color-mix(in oklab, a share, b)` of two opaque colours.
pub(crate) fn mix_oklab(a: Hsla, share: f32, b: Hsla) -> Hsla {
    let linear = |c: f32| {
        if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    let coded = |c: f32| {
        let c = c.clamp(0.0, 1.0);
        if c <= 0.003_130_8 {
            c * 12.92
        } else {
            1.055 * c.powf(1.0 / 2.4) - 0.055
        }
    };
    // The cube roots of the cone responses. OKLab is a linear map of them, so
    // mixing them mixes OKLab.
    let cones = |color: Hsla| {
        let color = Rgba::from(color);
        let [r, g, b] = [color.r, color.g, color.b].map(linear);
        [
            0.412_221_46 * r + 0.536_332_55 * g + 0.051_445_995 * b,
            0.211_903_5 * r + 0.680_699_5 * g + 0.107_396_96 * b,
            0.088_302_46 * r + 0.281_718_85 * g + 0.629_978_7 * b,
        ]
        .map(f32::cbrt)
    };
    let (a, b) = (cones(a), cones(b));
    let [l, m, s] = [0, 1, 2].map(|i| (a[i] * share + b[i] * (1.0 - share)).powi(3));
    Rgba {
        r: coded(4.076_741_7 * l - 3.307_711_6 * m + 0.230_969_94 * s),
        g: coded(-1.268_438 * l + 2.609_757_4 * m - 0.341_319_4 * s),
        b: coded(-0.004_196_086_3 * l - 0.703_418_6 * m + 1.707_614_7 * s),
        a: 1.0,
    }
    .into()
}

/// `ring-ring`, the docs theme's focus colour.
pub(crate) fn focus_color(window: &Window, cx: &App) -> Hsla {
    rgb_a(
        if page_is_dark(window, cx) {
            0x737373
        } else {
            0xa1a1a1
        },
        1.0,
    )
}

/// A colour with a CSS `transition`: it fades whenever its target changes.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Fade {
    from: Hsla,
    to: Hsla,
    t: Transition,
}

impl Fade {
    pub fn new(color: Hsla) -> Self {
        Self {
            from: color,
            to: color,
            t: Transition::new(1.0),
        }
    }

    pub fn set(&mut self, color: Hsla, now: Instant, duration: Duration, easing: Easing) {
        if self.to != color {
            self.from = self.value(now);
            self.to = color;
            self.t.replay(0.0, 1.0, duration, easing);
        }
    }

    pub fn value(&self, now: Instant) -> Hsla {
        mix(self.from, self.to, self.t.value(now))
    }

    pub fn is_animating(&self, now: Instant) -> bool {
        self.t.is_animating(now)
    }
}

/// Seconds since `start`, or long ago when nothing has played yet.
pub(crate) fn since(start: Option<Instant>, now: Instant) -> f32 {
    start.map_or(f32::MAX, |start| {
        now.saturating_duration_since(start).as_secs_f32()
    })
}

// ---------------------------------------------------------------------------
// Text
// ---------------------------------------------------------------------------

/// The inherited font at `weight`, with `tabular-nums` when asked.
pub(crate) fn font(weight: FontWeight, tabular: bool, window: &Window) -> Font {
    let mut font = window.text_style().font();
    font.weight = weight;
    if tabular {
        font.features = FontFeatures(Arc::new(vec![("tnum".into(), 1)]));
    }
    font
}

pub(crate) fn text(label: SharedString, font: &Font, window: &Window) -> ShapedLine {
    shape(label, font, TEXT, window)
}

/// Paints a line from `left`, centred on `cy`. Turned glyphs stay upright.
pub(crate) fn paint_text(
    line: &ShapedLine,
    (left, cy): V2,
    color: Hsla,
    at: Affine,
    window: &mut Window,
) {
    if color.a <= 0.002 {
        return;
    }
    let baseline = cy + (line.ascent - line.descent).as_f32() / 2.0;
    let size = line.font_size * at.factor();
    for run in &line.runs {
        for glyph in &run.glyphs {
            let (x, y) = at.apply((left + glyph.position.x.as_f32(), baseline));
            let origin = point(px(x), px(y));
            if glyph.is_emoji {
                window.paint_emoji(origin, run.font_id, glyph.id, size).ok();
            } else {
                window
                    .paint_glyph(origin, run.font_id, glyph.id, size, color)
                    .ok();
            }
        }
    }
}

/// `1234567` → `1,234,567`, and `-1234` → `-1,234`.
pub(crate) fn grouped(value: i64) -> String {
    let digits = value.unsigned_abs().to_string();
    let mut out = String::from(if value < 0 { "-" } else { "" });
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// How far a digit travels as it rolls: 80% of its line.
const ROLL: f32 = LINE * 0.8;
const ROLL_SPRING: SpringConfig = SpringConfig::new(380.0, 28.0);

struct Rolling {
    char: char,
    y: Spring,
    opacity: Spring,
    leaving: bool,
}

impl Rolling {
    fn at_rest(char: char) -> Self {
        Self {
            char,
            y: Spring::new(0.0, ROLL_SPRING),
            opacity: Spring::new(1.0, ROLL_SPRING),
            leaving: false,
        }
    }
}

/// A number that rolls only the digits that change.
#[derive(Default)]
pub(crate) struct Roller {
    value: Option<i64>,
    /// Places from the right, each with its digit and the ones still leaving.
    places: Vec<Vec<Rolling>>,
}

/// One frame of a [`Roller`]: `(digit, offset, opacity)` per place, from the right.
#[derive(Clone, Default)]
pub(crate) struct Count(Vec<Vec<(char, f32, f32)>>);

impl Roller {
    /// Shows `value` and returns this frame, and whether it is still rolling.
    pub fn frame(&mut self, value: i64, now: Instant) -> (Count, bool) {
        if self.value != Some(value) {
            let up = self.value.is_some_and(|old| value > old);
            self.value = Some(value);
            let chars: Vec<char> = grouped(value).chars().rev().collect();
            self.places.truncate(chars.len());
            for (i, &char) in chars.iter().enumerate() {
                match self.places.get_mut(i) {
                    Some(place) => roll(place, char, up),
                    // A new place just appears.
                    None => self.places.push(vec![Rolling::at_rest(char)]),
                }
            }
        }
        let mut rolling = false;
        let frame = self
            .places
            .iter_mut()
            .map(|place| {
                let mut out = Vec::with_capacity(place.len());
                place.retain_mut(|digit| {
                    let (y, opacity) = (digit.y.value(now), digit.opacity.value(now));
                    let settled = digit.y.is_settled() && digit.opacity.is_settled();
                    rolling |= !settled;
                    out.push((digit.char, y, opacity.clamp(0.0, 1.0)));
                    !(digit.leaving && settled)
                });
                out
            })
            .collect();
        (Count(frame), rolling)
    }
}

fn roll(place: &mut Vec<Rolling>, char: char, up: bool) {
    if place.iter().any(|d| d.char == char && !d.leaving) {
        return;
    }
    let below = if up { ROLL } else { -ROLL };
    let mut known = false;
    for digit in place.iter_mut() {
        digit.leaving = digit.char != char;
        known |= !digit.leaving;
        digit.y.set_target(if digit.leaving { -below } else { 0.0 });
        digit
            .opacity
            .set_target(if digit.leaving { 0.0 } else { 1.0 });
    }
    if !known {
        let mut digit = Rolling::at_rest(char);
        digit.y = Spring::new(below, ROLL_SPRING);
        digit.y.set_target(0.0);
        digit.opacity = Spring::new(0.0, ROLL_SPRING);
        digit.opacity.set_target(1.0);
        place.push(digit);
    }
}

/// The width of a zero. CSS `1ch` is this without `tabular-nums`.
fn zero(font: &Font, window: &Window) -> f32 {
    text("0".into(), font, window).width.as_f32()
}

/// `min-width` that fits every one of `totals`, so voting never moves anything.
pub(crate) fn count_width(
    totals: impl IntoIterator<Item = i64>,
    font: &Font,
    window: &Window,
) -> f32 {
    let longest = totals.into_iter().map(|n| grouped(n).len()).max();
    let plain = Font {
        features: FontFeatures::default(),
        ..font.clone()
    };
    longest.unwrap_or(0) as f32 * zero(&plain, window)
}

/// Paints a count centred in the `width` right of `left`, on the line at `cy`.
#[allow(clippy::too_many_arguments)]
pub(crate) fn paint_count(
    count: &Count,
    font: &Font,
    (left, cy): V2,
    width: f32,
    color: Hsla,
    at: Affine,
    window: &mut Window,
) {
    let ch = zero(font, window);
    let cell = |c: char, window: &Window| {
        if c.is_ascii_digit() {
            ch
        } else {
            text(c.to_string().into(), font, window).width.as_f32()
        }
    };
    // While a place rolls, its newest digit sets the width.
    let cells: Vec<f32> = count
        .0
        .iter()
        .map(|place| place.last().map_or(0.0, |d| cell(d.0, window)))
        .collect();
    let mut x = left + (width + cells.iter().sum::<f32>()) / 2.0;
    for (place, w) in count.0.iter().zip(cells) {
        x -= w;
        // Each place clips its digits to one line, wherever the pill has moved it.
        let (cx, middle) = at.apply((x + w / 2.0, cy));
        let half = (w * at.factor() / 2.0 + 1.0, LINE * at.factor() / 2.0);
        let mask = Bounds {
            origin: point(px(cx - half.0), px(middle - half.1)),
            size: size(px(half.0 * 2.0), px(half.1 * 2.0)),
        };
        window.with_content_mask(Some(ContentMask { bounds: mask }), |window| {
            for &(char, y, opacity) in place {
                let glyph = text(char.to_string().into(), font, window);
                let inset = (w - glyph.width.as_f32()) / 2.0;
                paint_text(
                    &glyph,
                    (x + inset, cy + y),
                    color.opacity(opacity),
                    at,
                    window,
                );
            }
        });
    }
}

// ---------------------------------------------------------------------------
// Two-sided pills
// ---------------------------------------------------------------------------

/// Hover, press and focus of one half of a pill.
pub(crate) struct Side {
    hovered: bool,
    pressed: bool,
    /// 0 = rest, 1 = hovered, 2 = pressed.
    level: Transition,
    keyboard: bool,
    pub focus: FocusHandle,
}

impl Side {
    pub fn new(cx: &App) -> Self {
        Self {
            hovered: false,
            pressed: false,
            level: Transition::new(0.0),
            keyboard: false,
            focus: cx.focus_handle().tab_stop(true),
        }
    }

    fn settle(&mut self) -> bool {
        let level = match (self.pressed, self.hovered) {
            (true, _) => 2.0,
            (false, true) => 1.0,
            (false, false) => 0.0,
        };
        self.level.animate_to(level, ms(150), Easing::STANDARD)
    }

    pub fn hovered(&self) -> bool {
        self.hovered
    }

    pub fn frame(&self, disabled: bool, now: Instant, window: &Window) -> SideFrame {
        SideFrame {
            level: if disabled { 0.0 } else { self.level.value(now) },
            focused: !disabled
                && (self.keyboard || window.last_input_was_keyboard())
                && self.focus.is_focused(window),
            animating: self.level.is_animating(now),
        }
    }
}

impl Pressable for Side {
    fn set_hovered(&mut self, hovered: bool) -> bool {
        self.hovered = hovered;
        self.settle()
    }
    fn press(&mut self, keyboard: bool, _: &mut Window, _: &mut App) -> bool {
        self.keyboard = keyboard;
        self.pressed = true;
        self.settle()
    }
    fn release(&mut self, _: &mut Window, _: &mut App) -> bool {
        self.pressed = false;
        self.settle()
    }
}

#[derive(Clone, Copy)]
pub(crate) struct SideFrame {
    level: f32,
    pub focused: bool,
    pub animating: bool,
}

impl SideFrame {
    /// The wash over the pill: `hover` and `active` are the opacity of each state.
    pub fn wash(&self, ink: u32, hover: f32, active: f32) -> Hsla {
        rgb_a(
            ink,
            if self.level < 1.0 {
                hover * self.level
            } else {
                hover + (active - hover) * (self.level - 1.0)
            },
        )
    }
}

// ---------------------------------------------------------------------------
// Single buttons
// ---------------------------------------------------------------------------

/// Hover, press and focus of a whole button that shrinks while held.
pub(crate) struct Press {
    pub hovered: bool,
    /// Scale while held.
    depth: f32,
    down: (Duration, Easing),
    up: (Duration, Easing),
    scale: Transition,
    keyboard: bool,
    pub focus: FocusHandle,
}

impl Press {
    pub fn new(depth: f32, down: (Duration, Easing), up: (Duration, Easing), cx: &App) -> Self {
        Self {
            hovered: false,
            depth,
            down,
            up,
            scale: Transition::new(1.0),
            keyboard: false,
            focus: cx.focus_handle().tab_stop(true),
        }
    }

    pub fn press(&mut self, keyboard: bool) -> bool {
        self.keyboard = keyboard;
        self.scale.animate_to(self.depth, self.down.0, self.down.1)
    }

    pub fn release(&mut self) -> bool {
        self.scale.animate_to(1.0, self.up.0, self.up.1)
    }

    pub fn scale(&self, now: Instant) -> f32 {
        self.scale.value(now)
    }

    pub fn is_animating(&self, now: Instant) -> bool {
        self.scale.is_animating(now)
    }

    /// The focus ring to paint, if any.
    pub fn focus_ring(&self, disabled: bool, window: &Window, cx: &App) -> Option<FocusRing> {
        focus_ring(&self.focus, self.keyboard, disabled, window, cx)
    }
}

/// Whether the pointer or the focus has come to a button. The last change wins,
/// as with `pointerenter`, `pointerleave`, `focus` and `blur` listeners.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Near {
    near: bool,
    hovered: bool,
    focused: bool,
}

impl Near {
    pub fn update(&mut self, hovered: bool, focused: bool) -> bool {
        if self.hovered != hovered {
            self.near = hovered;
        } else if self.focused != focused {
            self.near = focused;
        }
        (self.hovered, self.focused) = (hovered, focused);
        self.near
    }
}

pub(crate) fn focus_ring(
    focus: &FocusHandle,
    keyboard: bool,
    disabled: bool,
    window: &Window,
    cx: &App,
) -> Option<FocusRing> {
    let shown =
        !disabled && (keyboard || window.last_input_was_keyboard()) && focus.is_focused(window);
    shown.then(|| FocusRing {
        color: focus_color(window, cx),
        page: page_background(window, cx),
    })
}

/// State that only needs [`Press`]'s own reaction to the pointer and keyboard.
pub(crate) trait Pressed: 'static {
    fn press_state(&mut self) -> &mut Press;
}

impl<T: Pressed> Pressable for T {
    fn set_hovered(&mut self, hovered: bool) -> bool {
        let press = self.press_state();
        std::mem::replace(&mut press.hovered, hovered) != hovered
    }
    fn press(&mut self, keyboard: bool, _: &mut Window, _: &mut App) -> bool {
        self.press_state().press(keyboard)
    }
    fn release(&mut self, _: &mut Window, _: &mut App) -> bool {
        self.press_state().release()
    }
}

#[derive(Clone, Copy)]
pub(crate) struct FocusRing {
    color: Hsla,
    page: Hsla,
}

impl FocusRing {
    /// Paints it around a `width`-wide button, with the page showing inside.
    pub fn paint(&self, width: f32, radius: f32, at: Affine, window: &mut Window) {
        self.paint_box((width, HEIGHT), radius, at, window);
    }

    /// The same around a button of another height.
    pub fn paint_box(&self, size: V2, radius: f32, at: Affine, window: &mut Window) {
        let bounds = at.bounds((0.0, 0.0), size);
        paint_ring(bounds, radius * at.factor(), self.color, self.page, window);
    }
}

/// `ring-2 ring-offset-2` whose corners grow with it, as they do in CSS. Fills
/// the inside with the page, so see-through buttons stay see-through.
pub(crate) fn paint_ring(
    bounds: Bounds<Pixels>,
    radius: f32,
    ring: Hsla,
    page: Hsla,
    window: &mut Window,
) {
    for (grow, color) in [(4.0, ring), (2.0, page)] {
        window.paint_quad(quad(
            bounds.dilate(px(grow)),
            px(radius + grow),
            color,
            px(0.0),
            transparent_black(),
            Default::default(),
        ));
    }
}

/// A button drawn entirely by `paint`, which gets its top left corner.
pub(crate) fn painted_button(
    id: ElementId,
    width: f32,
    disabled: bool,
    paint: impl FnOnce(V2, &mut Window) + 'static,
) -> Stateful<Div> {
    painted_box(id, (width, HEIGHT), disabled, paint)
}

/// The same for a button of another height.
pub(crate) fn painted_box(
    id: ElementId,
    (width, height): V2,
    disabled: bool,
    paint: impl FnOnce(V2, &mut Window) + 'static,
) -> Stateful<Div> {
    div()
        .id(id)
        .role(Role::Button)
        .relative()
        .flex_none()
        .w(px(width))
        .h(px(height))
        .when(disabled, |el| el.opacity(0.5).cursor_not_allowed())
        .child(
            canvas(
                |_, _, _| {},
                move |bounds, _, window, _| {
                    paint((bounds.origin.x.as_f32(), bounds.origin.y.as_f32()), window);
                },
            )
            .absolute()
            .top_0()
            .left_0()
            .size_full(),
        )
}

/// How a [`Glide`] gets there.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Curve {
    /// Seconds and easing.
    Ease(f32, Easing),
    /// Stiffness and damping.
    Spring(f32, f32),
}

/// One value of a motion `animate` prop: it heads for a new target after a
/// delay, from wherever it is.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Glide {
    from: f32,
    to: f32,
    start: Option<Instant>,
    delay: f32,
    curve: Curve,
}

impl Glide {
    pub fn new(value: f32) -> Self {
        Self {
            from: value,
            to: value,
            start: None,
            delay: 0.0,
            curve: Curve::Ease(0.0, Easing::Linear),
        }
    }

    pub fn head_for(&mut self, to: f32, now: Instant, delay: f32, curve: Curve) {
        if self.to != to {
            *self = Self {
                from: self.value(now),
                to,
                start: Some(now),
                delay,
                curve,
            };
        }
    }

    pub fn target(&self) -> f32 {
        self.to
    }

    pub fn value(&self, now: Instant) -> f32 {
        let t = since(self.start, now) - self.delay;
        let share = match self.curve {
            Curve::Ease(duration, _) if t >= duration => 1.0,
            Curve::Ease(duration, easing) => easing.apply(t / duration),
            Curve::Spring(stiffness, damping) => spring_at(t, stiffness, damping),
        };
        self.from + (self.to - self.from) * share
    }

    pub fn is_animating(&self, now: Instant) -> bool {
        let length = match self.curve {
            Curve::Ease(duration, _) => duration,
            // The swing has faded to a few thousandths by then.
            Curve::Spring(_, damping) => 12.0 / damping,
        };
        since(self.start, now) < self.delay + length
    }
}

/// A `{ type: "spring", stiffness, damping }` from 0 to 1, `t` seconds in.
pub(crate) fn spring_at(t: f32, stiffness: f32, damping: f32) -> f32 {
    if t <= 0.0 {
        return 0.0;
    }
    let decay = damping / 2.0;
    let wave = (stiffness - decay * decay).max(0.01).sqrt();
    // `t` is huge once nothing plays, where the sine would lose its meaning.
    let t = t.min(10.0);
    let (sin, cos) = (wave * t).sin_cos();
    1.0 - (-decay * t).exp() * (cos + decay / wave * sin)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transforms_apply_in_css_order() {
        let at = Affine::translate(10.0, 0.0).then(Affine::rotate(90.0));
        let (x, y) = at.apply((1.0, 0.0));
        assert!((x - 10.0).abs() < 1e-5 && (y - 1.0).abs() < 1e-5);
        let still = Affine::rotate(40.0).about((3.0, 4.0)).apply((3.0, 4.0));
        assert!((still.0 - 3.0).abs() < 1e-5 && (still.1 - 4.0).abs() < 1e-5);
    }

    #[test]
    fn groups_thousands_and_keeps_the_sign() {
        assert_eq!(grouped(0), "0");
        assert_eq!(grouped(4269), "4,269");
        assert_eq!(grouped(-1234567), "-1,234,567");
        assert_eq!(grouped(-999), "-999");
    }

    #[test]
    fn only_changed_digits_roll_and_then_rest() {
        let mut roller = Roller::default();
        let mut now = Instant::now();
        assert!(!roller.frame(4269, now).1);
        let (count, rolling) = roller.frame(4270, now);
        assert!(rolling);
        let sizes: Vec<_> = count.0.iter().map(Vec::len).collect();
        assert_eq!(sizes, [2, 2, 1, 1, 1]);
        for _ in 0..200 {
            now += Duration::from_millis(16);
            roller.frame(4270, now);
        }
        let (count, rolling) = roller.frame(4270, now);
        assert!(!rolling);
        assert!(count.0.iter().all(|place| place.len() == 1));
    }

    #[test]
    fn a_new_place_appears_without_rolling() {
        let mut roller = Roller::default();
        let now = Instant::now();
        roller.frame(999, now);
        let (count, _) = roller.frame(1000, now);
        assert_eq!(count.0.len(), 5);
        assert_eq!(count.0[4], [('1', 0.0, 1.0)]);
    }

    #[test]
    fn growing_moves_every_edge_outwards() {
        let square = vec![
            (0.0, 0.0),
            (0.0, 10.0),
            (10.0, 10.0),
            (10.0, 0.0),
            (0.0, 0.0),
        ];
        let big = grown(&vec![(square, true)], 2.0);
        assert!((signed_area(&big[0].0) / 2.0 - 14.0 * 14.0).abs() < 1e-3);
    }

    #[test]
    fn a_glide_waits_then_starts_from_where_it_is() {
        let now = Instant::now();
        let mut glide = Glide::new(0.0);
        assert!(!glide.is_animating(now));
        glide.head_for(1.0, now, 0.1, Curve::Ease(0.2, Easing::Linear));
        assert_eq!(glide.value(now + ms(50)), 0.0);
        assert!((glide.value(now + ms(200)) - 0.5).abs() < 1e-3);
        glide.head_for(0.0, now + ms(200), 0.0, Curve::Spring(420.0, 22.0));
        assert!((glide.value(now + ms(200)) - 0.5).abs() < 1e-3);
        assert!(!glide.is_animating(now + ms(900)));
        assert!(glide.value(now + ms(900)).abs() < 0.01);
    }

    #[test]
    fn oklab_mixes_like_css() {
        // color-mix(in oklab, #ff2d55 45%, white), as Chrome resolves it.
        let hex = |c: Hsla| {
            let c = Rgba::from(c);
            [c.r, c.g, c.b].map(|c| (c * 255.0).round() as i32)
        };
        let white = rgb_a(0xffffff, 1.0);
        let red = rgb_a(0xff2d55, 1.0);
        for (got, want) in hex(mix_oklab(red, 1.0, white)).iter().zip([255, 45, 85]) {
            assert!((got - want).abs() <= 1);
        }
        let grey = hex(mix_oklab(white, 0.5, rgb_a(0, 1.0)));
        assert_eq!(grey, [99, 99, 99]);
    }

    #[test]
    fn leaving_a_focused_button_counts_as_leaving() {
        let mut near = Near::default();
        assert!(near.update(true, false));
        assert!(near.update(true, true));
        assert!(!near.update(false, true));
        assert!(near.update(true, true));
        assert!(!near.update(true, false));
    }

    #[test]
    fn clipping_keeps_what_is_inside_the_pill() {
        let hull = pill_outline(100.0, Affine::IDENTITY);
        let inside = [(40.0, 10.0), (60.0, 10.0), (60.0, 20.0), (40.0, 20.0)];
        assert_eq!(clip_convex(&inside, &hull), inside);
        let outside = [(-40.0, 10.0), (-20.0, 10.0), (-20.0, 20.0)];
        assert!(clip_convex(&outside, &hull).is_empty());
    }
}
