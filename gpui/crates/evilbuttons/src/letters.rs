//! Letters that turn, stretch and get cut, plus font lookup.
//!
//! GPUI paints glyphs upright only and doesn't give out their outlines. So a
//! turned glyph is painted many times through tiny masks, each time shifted so
//! that the right part of it shows. A small turn needs few, large tiles; a half
//! turn needs one per pixel. It works with any font on every platform.

use std::cell::OnceCell;
use std::collections::HashSet;

use gpui::{
    Bounds, ContentMask, Font, FontStyle, FontWeight, Hsla, ShapedLine, Window, point, px, size,
};

use crate::social::{Affine, V2, paint_text};
use crate::surface::shadow;

/// How far (in device pixels) a tile may be off at its corners.
const SLACK: f32 = 0.5;
const LARGEST: i32 = 64;

/// The inside of a cut-out: positive inside, in the units of the text's position.
pub(crate) type Cut<'a> = &'a dyn Fn(V2) -> f32;

/// Paints a line from `left`, centred on `cy`, under any transform. With `cut`,
/// only the part inside it.
pub(crate) fn paint_letters(
    line: &ShapedLine,
    (left, cy): V2,
    color: Hsla,
    at: Affine,
    cut: Option<Cut>,
    window: &mut Window,
) {
    if color.a <= 0.002 || at.factor() < 0.02 {
        return;
    }
    if cut.is_none() && at.is_plain() {
        paint_text(line, (left, cy), color, at, window);
        return;
    }
    let dpr = window.scale_factor();
    let size_ = line.font_size.as_f32();
    // Rasterized at the largest scale of the two axes, in half pixel steps.
    let drawn = ((size_ * at.stretch() * 2.0).round() / 2.0).max(1.0);
    let zoom = drawn / size_ * dpr;
    let baseline = cy + (line.ascent - line.descent).as_f32() / 2.0;
    let [a, b, c, d] = at.linear().map(|n| n * dpr / zoom);
    let det = a * d - b * c;
    if det.abs() < 1e-4 {
        return;
    }
    // From device pixels back to the glyph's own.
    let back = [d / det, -b / det, -c / det, a / det];
    let off = [back[0] - 1.0, back[1], back[2], back[3] - 1.0];
    let drift = off.iter().map(|n| n * n).sum::<f32>().sqrt();
    // A power of two, so a tile splits evenly.
    let tile = ((SLACK / drift.max(1e-3)) as i32).clamp(1, LARGEST);
    let tile = 1 << tile.ilog2();

    let em = size_ * zoom;
    let (top, bottom) = (-line.ascent.as_f32() * zoom, line.descent.as_f32() * zoom);
    let glyphs: Vec<_> = line
        .runs
        .iter()
        .flat_map(|run| run.glyphs.iter().map(move |glyph| (run.font_id, glyph)))
        .collect();
    let everything = window.content_mask().bounds;
    window.paint_layer(everything, |window| {
        for (i, (font_id, glyph)) in glyphs.iter().enumerate() {
            let x = glyph.position.x.as_f32();
            let next = glyphs.get(i + 1).map_or(line.width, |g| g.1.position.x);
            let origin = at.apply((left + x, baseline));
            let origin = (origin.0 * dpr, origin.1 * dpr);
            // The glyph's own box, with room for overhangs.
            let low = (-0.2 * em, top);
            let high = ((next.as_f32() - x) * zoom + 0.2 * em, bottom);
            let corners = [low, (high.0, low.1), high, (low.0, high.1)]
                .map(|p| (a * p.0 + c * p.1 + origin.0, b * p.0 + d * p.1 + origin.1));
            let span = |axis: fn(&V2) -> f32| {
                let (lo, hi) = corners
                    .iter()
                    .map(axis)
                    .fold((f32::MAX, f32::MIN), |(lo, hi), v| (lo.min(v), hi.max(v)));
                ((lo / tile as f32).floor() as i32)..((hi / tile as f32).ceil() as i32)
            };
            let source = |p: V2| {
                let (x, y) = (p.0 - origin.0, p.1 - origin.1);
                (back[0] * x + back[2] * y, back[1] * x + back[3] * y)
            };
            let mut stamp = |x: i32, y: i32, side: i32| {
                let middle = (x as f32 + side as f32 / 2.0, y as f32 + side as f32 / 2.0);
                let p = source(middle);
                let reach = side as f32;
                if p.0 < low.0 - reach
                    || p.0 > high.0 + reach
                    || p.1 < low.1 - reach
                    || p.1 > high.1 + reach
                {
                    return;
                }
                let dev = |v: f32| px(v / dpr);
                let mask = ContentMask {
                    bounds: Bounds {
                        origin: point(dev(x as f32), dev(y as f32)),
                        size: size(dev(side as f32), dev(side as f32)),
                    },
                };
                let from = point(dev(middle.0 - p.0), dev(middle.1 - p.1));
                window.with_content_mask(Some(mask), |window| {
                    if glyph.is_emoji {
                        window.paint_emoji(from, *font_id, glyph.id, px(drawn)).ok();
                    } else {
                        window
                            .paint_glyph(from, *font_id, glyph.id, px(drawn), color)
                            .ok();
                    }
                });
            };
            let scale = at.factor() * dpr;
            for ty in span(|p| p.1) {
                for tx in span(|p| p.0) {
                    let Some(cut) = cut else {
                        stamp(tx * tile, ty * tile, tile);
                        continue;
                    };
                    let inside = |p: V2| {
                        let p = source(p);
                        cut((left + x + p.0 / zoom, baseline + p.1 / zoom)) * scale
                    };
                    split(tx * tile, ty * tile, tile, &inside, &mut stamp);
                }
            }
        }
    });
}

/// Calls `stamp` for the parts of a tile that are `inside`, halving it along the edge.
fn split(
    x: i32,
    y: i32,
    side: i32,
    inside: &impl Fn(V2) -> f32,
    stamp: &mut impl FnMut(i32, i32, i32),
) {
    let half = side as f32 / 2.0;
    let depth = inside((x as f32 + half, y as f32 + half));
    if depth > half * 1.5 || (side == 1 && depth > 0.0) {
        stamp(x, y, side);
    } else if side > 1 && depth > -half * 1.5 {
        let half = side / 2;
        for (dx, dy) in [(0, 0), (half, 0), (0, half), (half, half)] {
            split(x + dx, y + dy, half, inside, stamp);
        }
    }
}

thread_local! {
    /// Families that can be used. Listing them is slow, so it happens once.
    static INSTALLED: OnceCell<HashSet<String>> = const { OnceCell::new() };
}

/// The first of `families` that is installed, or the inherited font. Asking
/// GPUI for a missing font can panic, so this looks at the list instead.
pub(crate) fn font_named(
    families: &[&'static str],
    weight: FontWeight,
    style: FontStyle,
    window: &Window,
) -> Font {
    let mut font = window.text_style().font();
    font.weight = weight;
    font.style = style;
    let family = INSTALLED.with(|installed| {
        let installed =
            installed.get_or_init(|| HashSet::from_iter(window.text_system().all_font_names()));
        families.iter().find(|&&family| installed.contains(family))
    });
    if let Some(&family) = family {
        font.family = family.into();
    }
    font
}

/// Lines of one letter each, with their left edges and the total width.
pub(crate) fn spread(letters: Vec<ShapedLine>, gap: f32) -> (Vec<(ShapedLine, f32)>, f32) {
    let mut x = 0.0;
    let placed = letters
        .into_iter()
        .map(|letter| {
            let left = x;
            x += letter.width.as_f32() + gap;
            (letter, left)
        })
        .collect();
    (placed, x)
}

/// A soft copy of a line, like one CSS `text-shadow` without an offset.
pub(crate) fn paint_glow(
    line: &ShapedLine,
    (left, cy): V2,
    sigma: f32,
    color: Hsla,
    at: Affine,
    window: &mut Window,
) {
    if sigma > 5.0 {
        // Too wide for stacked copies, which would be too faint to add up.
        // Nothing is left of the strokes by then, so a blurred box will do.
        let (wide, size) = (line.width.as_f32(), line.font_size.as_f32());
        let corner = (left + 0.08 * wide, cy - 0.36 * size);
        let ink = at.bounds(corner, (0.84 * wide, 0.72 * size));
        let glow = shadow(0.0, 0.0, sigma * 2.0, 0.0, color.opacity(INK), false);
        window.paint_drop_shadows(ink, px(0.0).into(), &[glow]);
        return;
    }
    for (x, y, weight) in haze((1.6 / sigma).min(0.8)) {
        let to = (left + x * sigma, cy + y * sigma);
        paint_letters(line, to, color.opacity(weight), at, None, window);
    }
}

/// The share of a letter's box that its strokes cover.
const INK: f32 = 0.4;

/// Shifts (in sigmas, `step` apart) and weights that together blur a letter.
fn haze(step: f32) -> impl Iterator<Item = (f32, f32, f32)> {
    let reach = (2.5 / step).ceil() as i32;
    let bell =
        move |x: f32, y: f32| (-(x * x + y * y) / 2.0).exp() * step * step / std::f32::consts::TAU;
    (-reach..=reach).flat_map(move |j| {
        (-reach..=reach).filter_map(move |i| {
            let (x, y) = (i as f32 * step, j as f32 * step);
            (x.hypot(y) <= 2.5).then(|| (x, y, bell(x, y)))
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_haze_adds_up_to_the_whole_letter() {
        for step in [0.8, 0.4] {
            let total: f32 = haze(step).map(|(_, _, weight)| weight).sum();
            assert!((0.93..1.02).contains(&total), "{total}");
        }
    }

    #[test]
    fn a_cut_tile_covers_its_inside_and_nothing_else() {
        // Everything left of x = 20.
        let mut covered = [[0; 64]; 64];
        split(0, 0, 64, &|p| 20.0 - p.0, &mut |x, y, side| {
            for row in &mut covered[y as usize..(y + side) as usize] {
                for cell in &mut row[x as usize..(x + side) as usize] {
                    *cell += 1;
                }
            }
        });
        for row in covered {
            assert!(row[..20].iter().all(|&n| n == 1));
            assert!(row[20..].iter().all(|&n| n == 0));
        }
    }
}
