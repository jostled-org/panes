use crate::place;
use panes::Rect;
#[derive(Default)]
pub struct Tooltip {
    active: bool,
    dismissed: bool,
}
impl Tooltip {
    pub fn update(&mut self, hovered: bool, focused: bool) {
        self.active = hovered || focused;
        self.dismissed &= self.active;
    }
    pub fn dismiss(&mut self) {
        self.dismissed = true;
    }
    pub fn place(&self, view: Rect, anchor: Rect, size: (f32, f32)) -> Option<Rect> {
        let below = anchor.y + anchor.h;
        let y = match below + size.1 <= view.y + view.h {
            true => below,
            false => anchor.y - size.1,
        };
        (self.active && !self.dismissed).then(|| place(view, (anchor.x, y), size))
    }
}
