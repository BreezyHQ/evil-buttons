//! AddToCartButton: a cart rolls in on one bad wheel, catches the box, and
//! leaves on two.

use gpui::{
    App, ClickEvent, Context, ElementId, FontWeight, Hsla, IntoElement, RenderOnce, ShapedLine,
    SharedString, StatefulInteractiveElement, Task, Window,
};
use std::{rc::Rc, sync::OnceLock};

use crate::interaction::{ClickHandler, wire};
use crate::motion::{Duration, Easing, Instant, Transition};
use crate::social::{
    Affine, Fade, FocusRing, HEIGHT, Press, Pressed, RADIUS, Runs, V2, clip_convex, fill_polygons,
    font, paint_pill, paint_text, painted_button, pill_outline, since, stroke_icon,
    stroke_icon_clipped, svg, text,
};
use crate::star_thief::{EASE_IN, frames, rounded_outline};
use crate::surface::{ms, rgb_a};

type AddHandler = Rc<dyn Fn(&mut Window, &mut App)>;

/// An add to cart button with a real trip to the shop.
///
/// ```ignore
/// AddToCartButton::new("add").on_add(|_, _| println!("added"))
/// ```
#[derive(IntoElement)]
pub struct AddToCartButton {
    id: ElementId,
    label: SharedString,
    added_label: SharedString,
    reset_after: Duration,
    disabled: bool,
    on_add: Option<AddHandler>,
    on_click: Option<ClickHandler>,
}

impl AddToCartButton {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            label: "Add to cart".into(),
            added_label: "Added".into(),
            reset_after: ms(1600),
            disabled: false,
            on_add: None,
            on_click: None,
        }
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    /// Label shown once the cart has left.
    pub fn added_label(mut self, label: impl Into<SharedString>) -> Self {
        self.added_label = label.into();
        self
    }

    /// How long before the button is ready again. Defaults to 1600ms.
    pub fn reset_after(mut self, reset_after: Duration) -> Self {
        self.reset_after = reset_after;
        self
    }

    /// Fired on click, before the cart rolls in.
    pub fn on_add(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_add = Some(Rc::new(handler));
        self
    }

    /// Fired before `on_add`. Call `window.prevent_default()` to stop the trip.
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

const PAD: f32 = 20.0;
const CART: f32 = 24.0;
const CHECK: f32 = 16.0;
const GAP: f32 = 6.0;

const LINEAR: Easing = Easing::Linear;
const OUT: Easing = Easing::EASE_OUT;
const IN_OUT: Easing = Easing::EASE_IN_OUT;

/// One trip: roll in, take the box, leave on two wheels.
const RIDE: f32 = 1.5;

/// The basket and one wheel, from Lucide's shopping-cart, ISC License.
fn cart() -> &'static (Runs, Runs) {
    static CARTS: OnceLock<(Runs, Runs)> = OnceLock::new();
    CARTS.get_or_init(|| {
        let basket =
            svg("M2.05 2.05h2l2.66 12.42a2 2 0 0 0 2 1.58h9.78a2 2 0 0 0 1.95-1.57l1.65-7.43H5.12");
        let wheel = (0..16)
            .map(|i| {
                let a = i as f32 * std::f32::consts::TAU / 16.0;
                (1.4 * a.cos(), 1.4 * a.sin())
            })
            .collect();
        (basket, vec![(wheel, true)])
    })
}

/// Where everything is, `t` seconds into the trip.
#[derive(Clone, Copy, Debug)]
struct Ride {
    /// Share of the button's width from its middle.
    x: f32,
    turn: f32,
    box_y: f32,
    box_turn: f32,
    wheel: f32,
}

fn ride(t: f32) -> Ride {
    let x = [
        (0.0, -0.72, OUT),
        (0.32, 0.0, LINEAR),
        (0.62, 0.0, OUT),
        (0.7, -0.05, EASE_IN),
        (1.0, 0.72, LINEAR),
    ];
    let turn = [
        (0.0, 0.0, IN_OUT),
        (0.26, 0.0, IN_OUT),
        (0.33, 9.0, IN_OUT),
        (0.4, 0.0, IN_OUT),
        (0.52, 0.0, IN_OUT),
        (0.55, 5.0, IN_OUT),
        (0.6, 0.0, IN_OUT),
        (0.68, 0.0, IN_OUT),
        (0.78, -24.0, IN_OUT),
        (1.0, -18.0, IN_OUT),
    ];
    let falls = |values: [f32; 5]| {
        let times = [0.0, 0.36, 0.52, 0.57, 0.62];
        let easings = [LINEAR, EASE_IN, OUT, EASE_IN, LINEAR];
        let keys = [0, 1, 2, 3, 4].map(|i| (times[i], values[i], easings[i]));
        frames(t, 0.0, RIDE, &keys)
    };
    // Every cart has one bad wheel.
    let wobble = [0.0, 1.6, -1.6, 1.6, -1.6, 0.0];
    let wobble: Vec<_> = wobble
        .into_iter()
        .enumerate()
        .map(|(i, x)| (i as f32 / 5.0, x, IN_OUT))
        .collect();
    Ride {
        x: frames(t, 0.0, RIDE, &x),
        turn: frames(t, 0.0, RIDE, &turn),
        box_y: falls([-30.0, -30.0, 1.0, -4.0, 1.0]),
        box_turn: falls([-30.0, -30.0, 0.0, 7.0, 4.0]),
        wheel: frames(t % 0.24, 0.0, 0.24, &wobble),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase {
    Idle,
    Riding,
    Added,
}

struct CartState {
    phase: Phase,
    since: Option<Instant>,
    press: Press,
    pill: Fade,
    /// How much of each label shows.
    label: Transition,
    added: Transition,
    reset_after: Duration,
    task: Option<Task<()>>,
}

impl CartState {
    fn enter(&mut self, phase: Phase) {
        self.phase = phase;
        self.since = Some(Instant::now());
        let shows = |on: bool| on as u8 as f32;
        self.label
            .animate_to(shows(phase == Phase::Idle), ms(180), OUT);
        self.added
            .animate_to(shows(phase == Phase::Added), ms(200), OUT);
    }

    fn set_off(&mut self, cx: &mut Context<Self>) {
        self.enter(Phase::Riding);
        self.task = Some(cx.spawn(async move |this, cx| {
            let timer = cx.background_executor().clone();
            timer.timer(Duration::from_secs_f32(RIDE)).await;
            let Ok(rest) = this.update(cx, |s, cx| {
                s.enter(Phase::Added);
                cx.notify();
                s.reset_after
            }) else {
                return;
            };
            timer.timer(rest).await;
            this.update(cx, |s, cx| {
                s.enter(Phase::Idle);
                cx.notify();
            })
            .ok();
        }));
        cx.notify();
    }
}

impl Pressed for CartState {
    fn press_state(&mut self) -> &mut Press {
        &mut self.press
    }
}

impl RenderOnce for AddToCartButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let color = |hovered: bool| rgb_a(if hovered { 0xf7ca00 } else { 0xffd814 }, 1.0);
        let state =
            window.use_keyed_state(self.id.clone(), cx, |_, cx: &mut Context<CartState>| {
                CartState {
                    phase: Phase::Idle,
                    since: None,
                    press: Press::new(
                        0.97,
                        (ms(100), Easing::EASE_OUT),
                        (ms(300), Easing::SPRINGY),
                        cx,
                    ),
                    pill: Fade::new(color(false)),
                    label: Transition::new(1.0),
                    added: Transition::new(0.0),
                    reset_after: self.reset_after,
                    task: None,
                }
            });

        let now = Instant::now();
        let disabled = self.disabled;
        let font = font(FontWeight::MEDIUM, false, window);
        let labels = [self.label.clone(), self.added_label.clone()].map(|s| text(s, &font, window));
        // Both labels share one cell, so the width never changes.
        let widths = [
            labels[0].width.as_f32(),
            CHECK + GAP + labels[1].width.as_f32(),
        ];
        let width = widths[0].max(widths[1]) + PAD * 2.0;

        let ring = state.read(cx).press.focus_ring(disabled, window, cx);
        let (face, focus, animating) = state.update(cx, |s, _| {
            s.reset_after = self.reset_after;
            s.pill.set(
                color(s.press.hovered && !disabled),
                now,
                ms(300),
                Easing::SPRINGY,
            );
            let t = since(s.since, now);
            let face = Face {
                width,
                widths,
                labels,
                phase: s.phase,
                t,
                scale: s.press.scale(now),
                pill: s.pill.value(now),
                label: s.label.value(now),
                added: s.added.value(now),
                focus: ring,
            };
            let playing = match s.phase {
                Phase::Idle => false,
                Phase::Riding => t < RIDE,
                Phase::Added => t < 0.4,
            };
            let animating = playing
                || s.press.is_animating(now)
                || s.pill.is_animating(now)
                || s.label.is_animating(now)
                || s.added.is_animating(now);
            (face, s.press.focus.clone(), animating)
        });
        if animating {
            window.request_animation_frame();
        }

        let phase = face.phase;
        let button = painted_button(self.id, width, disabled, move |origin, window| {
            face.paint(origin, window);
        })
        .aria_label(if phase == Phase::Added {
            self.added_label
        } else {
            self.label
        });

        let button = wire(button, &state, &focus, disabled);
        if disabled {
            return button;
        }
        let (on_click, on_add) = (self.on_click, self.on_add);
        button.on_click(move |event, window, cx| {
            // One box per trip.
            if state.read(cx).phase == Phase::Riding {
                return;
            }
            if let Some(handler) = &on_click {
                handler(event, window, cx);
            }
            if window.default_prevented() {
                return;
            }
            if let Some(handler) = &on_add {
                handler(window, cx);
            }
            state.update(cx, |s, cx| s.set_off(cx));
        })
    }
}

/// One frame of the button.
struct Face {
    width: f32,
    widths: [f32; 2],
    labels: [ShapedLine; 2],
    phase: Phase,
    /// Seconds since the phase began.
    t: f32,
    scale: f32,
    pill: Hsla,
    label: f32,
    added: f32,
    focus: Option<FocusRing>,
}

impl Face {
    fn paint(&self, origin: V2, window: &mut Window) {
        let middle = HEIGHT / 2.0;
        let at = Affine::translate(origin.0, origin.1)
            .then(Affine::scale(self.scale, self.scale).about((self.width / 2.0, middle)));
        let ink = rgb_a(0x0a0a0a, 1.0);
        if let Some(focus) = self.focus {
            focus.paint(self.width, RADIUS, at, window);
        }
        paint_pill(self.width, (0.0, self.width), at, self.pill, window);

        paint_text(
            &self.labels[0],
            (
                (self.width - self.widths[0]) / 2.0,
                middle - 10.0 * (1.0 - self.label),
            ),
            ink.opacity(self.label),
            at,
            window,
        );
        let left = (self.width - self.widths[1]) / 2.0;
        let y = middle + 10.0 * (1.0 - self.added);
        let ink_added = ink.opacity(self.added);
        paint_text(
            &self.labels[1],
            (left + CHECK + GAP, y),
            ink_added,
            at,
            window,
        );
        if self.phase == Phase::Added {
            let drawn = OUT.apply((self.t - 0.08) / 0.28);
            let grid = at.then(Affine::icon((left, y - CHECK / 2.0), CHECK, 24.0));
            stroke_icon(&check(drawn), grid, 2.6, ink_added, window);
        }
        if self.phase == Phase::Riding && self.t < RIDE {
            self.paint_cart(at, ink, window);
        }
    }

    /// The cart and its box, cut off at the pill's edge.
    fn paint_cart(&self, at: Affine, ink: Hsla, window: &mut Window) {
        let hull = pill_outline(self.width, at);
        let ride = ride(self.t);
        let corner = (
            (self.width - CART) / 2.0 + ride.x * self.width,
            (HEIGHT - CART) / 2.0,
        );
        let pivot = (corner.0 + CART * 0.35, corner.1 + CART * 0.95);
        let at = at.then(Affine::rotate(ride.turn).about(pivot));

        // The box falls behind the basket, then rides along in it.
        let box_at = at
            .then(Affine::translate(corner.0 + 9.0, corner.1 + ride.box_y))
            .then(Affine::rotate(ride.box_turn).about((5.0, 5.0)));
        let mut slab = |x: f32, y: f32, w: f32, h: f32, r: f32, color: u32| {
            let outline: Vec<V2> = rounded_outline(w, h, r)
                .into_iter()
                .map(|p| box_at.apply((p.0 + x, p.1 + y)))
                .collect();
            fill_polygons([clip_convex(&outline, &hull)], rgb_a(color, 1.0), window);
        };
        // Its edge is the cardboard under 25% black.
        slab(0.0, 0.0, 10.0, 10.0, 2.0, 0x7a4e2c);
        slab(1.0, 1.0, 8.0, 8.0, 1.0, 0xa3683a);
        slab(4.0, 0.0, 2.0, 10.0, 0.0, 0xe2b07e);

        let (basket, wheel) = cart();
        let grid = at.then(Affine::icon(corner, CART, 24.0));
        stroke_icon_clipped(basket, grid, 2.0, &hull, ink, window);
        for x in [8.0, 18.5 + ride.wheel] {
            let hub = grid.then(Affine::translate(x, 20.5));
            stroke_icon_clipped(wheel, hub, 2.0, &hull, ink, window);
        }
    }
}

/// The check mark, drawn up to `share` of its length.
fn check(share: f32) -> Runs {
    let points: [V2; 3] = [(20.0, 6.0), (9.0, 17.0), (4.0, 12.0)];
    let long = |a: V2, b: V2| (b.0 - a.0).hypot(b.1 - a.1);
    let total = long(points[0], points[1]) + long(points[1], points[2]);
    let mut left = total * share;
    let mut run = vec![points[0]];
    for pair in points.windows(2) {
        let length = long(pair[0], pair[1]);
        let part = (left / length).clamp(0.0, 1.0);
        if part <= 0.0 {
            break;
        }
        run.push((
            pair[0].0 + (pair[1].0 - pair[0].0) * part,
            pair[0].1 + (pair[1].1 - pair[0].1) * part,
        ));
        left -= length;
    }
    vec![(run, false)]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_trip_starts_and_ends_off_the_button() {
        assert_eq!(ride(0.0).x, -0.72);
        assert_eq!(ride(RIDE * 0.5).x, 0.0);
        assert_eq!(ride(RIDE).x, 0.72);
        // On two wheels.
        assert!(ride(RIDE * 0.78).turn < -23.0);
    }

    #[test]
    fn the_box_lands_in_the_cart_and_stays() {
        assert_eq!(ride(0.2).box_y, -30.0);
        assert!((ride(RIDE * 0.62).box_y - 1.0).abs() < 1e-3);
        assert!((ride(RIDE).box_y - 1.0).abs() < 1e-3);
    }

    #[test]
    fn the_check_draws_from_its_long_end() {
        assert_eq!(check(0.0)[0].0, [(20.0, 6.0)]);
        assert_eq!(check(1.0)[0].0.last(), Some(&(4.0, 12.0)));
    }
}
