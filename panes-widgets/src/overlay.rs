use crate::Key;
use panes::Rect;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Overlay {
    pub key: Key,
    pub bounds: Rect,
    pub modal: bool,
    pub dismiss_outside: bool,
}

impl Overlay {
    pub fn dialog(key: Key, bounds: Rect) -> Self {
        Self {
            key,
            bounds,
            modal: true,
            dismiss_outside: false,
        }
    }
    pub fn menu(key: Key, view: Rect, anchor: (f32, f32), size: (f32, f32)) -> Self {
        Self {
            key,
            bounds: place(view, anchor, size),
            modal: true,
            dismiss_outside: true,
        }
    }
    pub fn drawer(key: Key, view: Rect, width: f32, modal: bool) -> Self {
        let w = width.max(0.).min(view.w.max(0.));
        Self {
            key,
            bounds: Rect {
                x: view.x + view.w - w,
                w,
                ..view
            },
            modal,
            dismiss_outside: modal,
        }
    }
}

/// Clamp an overlay to the host's available viewport, including nonzero origins.
pub fn place(view: Rect, (x, y): (f32, f32), (w, h): (f32, f32)) -> Rect {
    let w = w.max(0.).min(view.w.max(0.));
    let h = h.max(0.).min(view.h.max(0.));
    Rect {
        x: x.min(view.x + view.w - w).max(view.x),
        y: y.min(view.y + view.h - h).max(view.y),
        w,
        h,
    }
}
