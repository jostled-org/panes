use crate::{GridFrame, GridTile, Skin, State, Typeface, surface};
use femtovg::{Align, Canvas, ErrorKind, Renderer};
use palette_core::femtovg::solid_paint;
use panes::Rect;
use panes_femtovg::{Clip, with_clip};

impl GridFrame {
    /// Paint visible cells under the caller's existing canvas transform and clip.
    pub fn draw(
        &self,
        canvas: &mut Canvas<impl Renderer>,
        face: Typeface,
        skin: &Skin,
        size: f32,
    ) -> Result<(), ErrorKind> {
        surface(canvas, self.bounds, 0., &solid_paint(&skin.background));
        self.tiles()
            .try_for_each(|tile| tile.draw(canvas, face, skin, size))
    }
}
impl GridTile {
    fn draw(
        &self,
        canvas: &mut Canvas<impl Renderer>,
        face: Typeface,
        skin: &Skin,
        size: f32,
    ) -> Result<(), ErrorKind> {
        let bounds = self.item.bounds;
        let (fill, ink) = match (self.focused, self.selected, self.cell()) {
            (true, ..) => (skin.accent, skin.on_accent()),
            (_, true, _) | (_, _, None) => (skin.surface, *skin.ink(self.label.tone, State::Ready)),
            _ => (skin.background, *skin.ink(self.label.tone, State::Ready)),
        };
        surface(canvas, bounds, 0., &solid_paint(&fill));
        if self.label.text.is_empty() {
            return Ok(());
        }
        let local = Rect {
            x: 0.,
            y: 0.,
            ..bounds
        };
        with_clip(canvas, &bounds, Clip::Rect, |canvas| {
            face.label(canvas, local, &self.label.text, size, Align::Center, &ink)
                .map(drop)
        })
    }
}
