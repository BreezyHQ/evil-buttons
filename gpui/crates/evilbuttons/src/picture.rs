//! Pictures computed pixel by pixel, for looks GPUI has no paint for (SVG
//! filters, blend modes). They are only computed again when they change.

use gpui::{Bounds, Context, RenderImage, Window, px};
use std::{cell::RefCell, rc::Rc, sync::Arc};

/// Holds the picture a button shows now. Clones share it.
pub(crate) struct Picture<K>(Rc<RefCell<Shown<K>>>);

type Shown<K> = Option<(K, Arc<RenderImage>)>;

impl<K> Clone for Picture<K> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}

impl<K: PartialEq + 'static> Picture<K> {
    /// `cx` is the button's state: the picture is freed together with it.
    pub fn new<S: 'static>(window: &Window, cx: &mut Context<S>) -> Self {
        let picture = Self(Rc::default());
        let held = picture.clone();
        cx.on_release_in(window, move |_, window, _| {
            if let Some((_, image)) = held.0.take() {
                window.drop_image(image).ok();
            }
        })
        .detach();
        picture
    }

    /// Paints the picture for `key`, calling `make` only if it is a new one.
    pub fn paint(
        &self,
        key: K,
        bounds: Bounds<gpui::Pixels>,
        make: impl FnOnce() -> Option<Arc<RenderImage>>,
        window: &mut Window,
    ) {
        let mut held = self.0.borrow_mut();
        if held.as_ref().is_none_or(|(shown, _)| *shown != key)
            && let Some(image) = make()
            && let Some((_, old)) = held.replace((key, image))
        {
            window.drop_image(old).ok();
        }
        if let Some((_, image)) = held.as_ref() {
            let corners = px(0.0).into();
            window
                .paint_image(bounds, bounds, corners, image.clone(), 0, false)
                .ok();
        }
    }
}
