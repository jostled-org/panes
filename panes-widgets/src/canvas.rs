use crate::{
    Alignment, Checkbox, Mark, Part, Skin, State, Tone, Typeface, Widget, focus_frame, surface,
};
use crate::{CanvasStyle, FocusStyle, Key, RowImage, canvas_style::inset, fitting::value_width};
use femtovg::{Align, Canvas, ErrorKind, ImageId, Path, Renderer};
use palette_core::{Color, femtovg::solid_paint};
use panes::{PanelId, Rect};
use panes_femtovg::{Clip, FemtoVgFrame, with_clip};

pub fn render_canvas<'a>(
    frame: &FemtoVgFrame<'_>,
    canvas: &mut Canvas<impl Renderer>,
    face: Typeface,
    skin: &Skin,
    lookup: impl FnMut(PanelId) -> Option<&'a Widget>,
) -> Result<(), ErrorKind> {
    CanvasStyle::default().render(frame, canvas, face, skin, lookup, |_, _| None)
}

impl Widget {
    /// Route a logical canvas event with the default style.
    pub fn canvas_input(&self, area: Rect, input: crate::Input) -> Option<crate::Intent> {
        CanvasStyle::default().input(self, area, input)
    }

    pub fn draw(
        &self,
        canvas: &mut Canvas<impl Renderer>,
        area: Rect,
        face: Typeface,
        skin: &Skin,
    ) -> Result<(), ErrorKind> {
        CanvasStyle::default().draw(self, canvas, area, face, skin)
    }
}

impl CanvasStyle {
    /// Draw the frame with the same styling and image lookup for every panel.
    pub fn render<'a>(
        &self,
        frame: &FemtoVgFrame<'_>,
        canvas: &mut Canvas<impl Renderer>,
        face: Typeface,
        skin: &Skin,
        lookup: impl FnMut(PanelId) -> Option<&'a Widget>,
        mut images: impl FnMut(Key, Key) -> Option<ImageId>,
    ) -> Result<(), ErrorKind> {
        self.render_with_row_images(frame, canvas, face, skin, lookup, |widget, row| {
            images(widget, row).map(RowImage::Original)
        })
    }

    /// Draw a frame with a mix of original images and text-colored icons.
    pub fn render_with_row_images<'a>(
        &self,
        frame: &FemtoVgFrame<'_>,
        canvas: &mut Canvas<impl Renderer>,
        face: Typeface,
        skin: &Skin,
        mut lookup: impl FnMut(PanelId) -> Option<&'a Widget>,
        mut images: impl FnMut(Key, Key) -> Option<RowImage>,
    ) -> Result<(), ErrorKind> {
        for panel in frame.panels() {
            if let Some(view) = lookup(panel.id) {
                self.draw_with_row_images(view, canvas, *panel.rect, face, skin, &mut images)?;
            }
        }
        Ok(())
    }

    /// Draw a single widget with the configured dimensions and focus treatment.
    pub fn draw(
        &self,
        widget: &Widget,
        canvas: &mut Canvas<impl Renderer>,
        area: Rect,
        face: Typeface,
        skin: &Skin,
    ) -> Result<(), ErrorKind> {
        self.draw_with_images(widget, canvas, area, face, skin, |_, _| None)
    }

    /// Resolve images by (widget key, item key). Missing images reserve no space.
    pub fn draw_with_images(
        &self,
        widget: &Widget,
        canvas: &mut Canvas<impl Renderer>,
        area: Rect,
        face: Typeface,
        skin: &Skin,
        mut images: impl FnMut(Key, Key) -> Option<ImageId>,
    ) -> Result<(), ErrorKind> {
        self.draw_with_row_images(widget, canvas, area, face, skin, |widget, row| {
            images(widget, row).map(RowImage::Original)
        })
    }

    /// Resolve each (widget key, item key) to an original image, an icon or no image.
    pub fn draw_with_row_images(
        &self,
        widget: &Widget,
        canvas: &mut Canvas<impl Renderer>,
        area: Rect,
        face: Typeface,
        skin: &Skin,
        mut images: impl FnMut(Key, Key) -> Option<RowImage>,
    ) -> Result<(), ErrorKind> {
        let style = self.normalized();
        let cursor = widget.cursor();
        for (index, (bounds, part)) in widget.layout(area).enumerate() {
            let paint = CellPaint {
                style: &style,
                image: image_key(part).and_then(|row| images(widget.key, row)),
                face,
                skin,
                state: match part.disabled {
                    true => State::Disabled,
                    false => widget.state,
                },
                focused: widget.focused && cursor == Some(index),
            };
            paint.draw(canvas, bounds, part)?;
        }
        Ok(())
    }
}

struct CellPaint<'a> {
    style: &'a CanvasStyle,
    image: Option<RowImage>,
    face: Typeface,
    skin: &'a Skin,
    state: State,
    focused: bool,
}

impl CellPaint<'_> {
    fn filled(&self) -> bool {
        self.focused && self.style.focus == FocusStyle::Fill
    }

    fn ink(&self, part: &Part) -> Color {
        if self.filled() {
            return self.skin.on_accent();
        }
        let tone = match part.mark {
            _ if part.tone != Tone::Neutral => part.tone,
            Mark::Link | Mark::Button | Mark::Icon => Tone::Accent,
            _ if part.selected => Tone::Accent,
            _ => part.tone,
        };
        *self.skin.ink(tone, self.state)
    }

    fn draw(
        &self,
        canvas: &mut Canvas<impl Renderer>,
        bounds: Rect,
        part: &Part,
    ) -> Result<(), ErrorKind> {
        let local = Rect {
            x: 0.,
            y: 0.,
            ..bounds
        };
        let area = match self.style.body(local, self.focused) {
            Some(area) => area,
            None => return Ok(()),
        };
        with_clip(canvas, &bounds, Clip::Rect, |canvas| {
            let color = self.ink(part);
            self.background(canvas, area, part, &color);
            let space = self.adornment(canvas, area, part, &color);
            let gutter = self.style.label_gutter;
            let label = Rect {
                x: area.x + space + gutter,
                w: (area.w - space - 2. * gutter).max(0.),
                ..area
            };
            let label = self.row_image(canvas, label, &color)?;
            self.label(canvas, label, part, &color)
        })
    }

    fn background(
        &self,
        canvas: &mut Canvas<impl Renderer>,
        area: Rect,
        part: &Part,
        color: &Color,
    ) {
        let skin = self.skin;
        let radius = self.style.radius;
        match part.mark {
            _ if self.filled() => surface(canvas, area, radius, &solid_paint(&skin.accent)),
            Mark::Text(_) | Mark::Metric => (),
            _ => surface(canvas, area, radius, &solid_paint(&skin.surface)),
        }
        if part.selected {
            surface(canvas, Rect { w: 3., ..area }, 1., &solid_paint(color));
        }
        if self.focused && self.style.focus == FocusStyle::Ring && self.style.ring_width > 0. {
            focus_frame(
                canvas,
                area,
                radius,
                self.style.ring_width,
                &skin.accent,
                &skin.background,
            );
        }
    }

    fn row_image(
        &self,
        canvas: &mut Canvas<impl Renderer>,
        label: Rect,
        color: &Color,
    ) -> Result<Rect, ErrorKind> {
        let side = self.style.image_size.min(label.w).min(label.h);
        if side <= 0. {
            return Ok(label);
        }
        let image = match self.image {
            Some(image) => image,
            None => return Ok(label),
        };
        let rect = Rect {
            x: label.x,
            y: label.center().1 - side * 0.5,
            w: side,
            h: side,
        };
        image.draw(canvas, rect, self.style.image_fit, self.style.radius, color)?;
        let advance = side + self.style.label_gutter;
        Ok(Rect {
            x: label.x + advance,
            w: (label.w - advance).max(0.),
            ..label
        })
    }

    fn label(
        &self,
        canvas: &mut Canvas<impl Renderer>,
        label: Rect,
        part: &Part,
        color: &Color,
    ) -> Result<(), ErrorKind> {
        if label.w <= 0. {
            return Ok(());
        }
        if let Some(value) = part
            .value
            .as_deref()
            .filter(|s| !s.is_empty() && self.style.value_size > 0.)
        {
            return self.pair(canvas, label, &part.text, value, color);
        }
        if self.style.text_size <= 0. {
            return Ok(());
        }
        if matches!(part.mark, Mark::Multiline) {
            return self.multiline(canvas, label, part, color);
        }
        let face = match part.mark {
            Mark::Metric => self.face.with_weight(600.).with_tabular_digits(),
            Mark::Heading | Mark::Button => self.face.with_weight(600.),
            _ => self.face,
        };
        let (size, align) = text_style(part.mark, self.style.text_size);
        face.label(canvas, label, &part.text, size, align, color)?;
        Ok(())
    }

    fn pair(
        &self,
        canvas: &mut Canvas<impl Renderer>,
        label: Rect,
        name: &str,
        value: &str,
        color: &Color,
    ) -> Result<(), ErrorKind> {
        let size = self.style.text_size;
        let value_size = self.style.value_size;
        if size == 0. || name.is_empty() {
            self.face
                .label(canvas, label, value, value_size, Align::Right, color)?;
            return Ok(());
        }
        let available = (label.w - self.style.label_gutter).max(0.);
        let width = value_width(
            available,
            self.face.width(canvas, name, size)?,
            self.face.width(canvas, value, value_size)?,
        );
        let left = Rect {
            w: available - width,
            ..label
        };
        let right = Rect {
            x: label.x + label.w - width,
            w: width,
            ..label
        };
        self.face
            .label(canvas, left, name, size, Align::Left, color)?;
        self.face
            .label(canvas, right, value, value_size, Align::Right, color)?;
        Ok(())
    }

    fn multiline(
        &self,
        canvas: &mut Canvas<impl Renderer>,
        rect: Rect,
        part: &Part,
        color: &Color,
    ) -> Result<(), ErrorKind> {
        let size = self.style.text_size;
        let lines =
            crate::label::editor_lines(&part.text, rect.w, |s| self.face.width(canvas, s, size))?;
        let height = self.face.line_height(size);
        for (index, line) in lines.iter().enumerate() {
            let row = Rect {
                y: rect.y + index as f32 * height,
                h: height,
                ..rect
            };
            if row.y >= rect.y + rect.h {
                break;
            }
            self.face
                .label(canvas, row, line, size, Align::Left, color)?;
        }
        Ok(())
    }

    fn adornment(
        &self,
        canvas: &mut Canvas<impl Renderer>,
        rect: Rect,
        part: &Part,
        color: &Color,
    ) -> f32 {
        let ink = match self.filled() {
            true => color,
            false => self.skin.ink(Tone::Accent, self.state),
        };
        match part.mark {
            Mark::Check(_) | Mark::Switch(_) | Mark::Radio(_) => {
                self.icon(canvas, rect, part.mark, ink)
            }
            Mark::Disclosure(expanded) => disclosure(canvas, rect, expanded, color),
            Mark::Slider(..) | Mark::Progress(_) | Mark::Loading(_) => {
                self.track(canvas, rect, part, ink)
            }
            _ => 0.,
        }
    }

    fn icon(&self, canvas: &mut Canvas<impl Renderer>, rect: Rect, mark: Mark, ink: &Color) -> f32 {
        let size = self.style.icon_size;
        if size == 0. {
            return 0.;
        }
        let scale = size / 16.;
        canvas.save();
        canvas.translate(
            rect.x + self.style.label_gutter,
            rect.center().1 - size * 0.5,
        );
        canvas.scale(scale, scale);
        let icon = Rect {
            x: 1.,
            y: 0.,
            w: 16.,
            h: 16.,
        };
        let advance = match mark {
            Mark::Check(value) => check(canvas, icon, value, ink),
            Mark::Switch(on) => self.switch(canvas, icon, on, ink),
            Mark::Radio(on) => self.radio(canvas, icon, on, ink),
            _ => 0.,
        };
        canvas.restore();
        advance * scale
    }
    fn switch(&self, canvas: &mut Canvas<impl Renderer>, icon: Rect, on: bool, ink: &Color) -> f32 {
        let (track, left) = match (on, self.filled()) {
            (true, _) => (ink, 15.),
            (false, true) => (ink, 2.),
            (false, false) => (&self.skin.muted, 2.),
        };
        surface(canvas, Rect { w: 29., ..icon }, 8., &solid_paint(track));
        surface(
            canvas,
            Rect {
                x: icon.x + left,
                y: icon.y + 2.,
                w: 12.,
                h: 12.,
            },
            6.,
            &solid_paint(self.cutout(&self.skin.background)),
        );
        37.
    }
    fn radio(&self, canvas: &mut Canvas<impl Renderer>, icon: Rect, on: bool, ink: &Color) -> f32 {
        surface(canvas, icon, 8., &solid_paint(ink));
        surface(
            canvas,
            inset(icon, 2.),
            6.,
            &solid_paint(self.cutout(&self.skin.surface)),
        );
        if on {
            surface(canvas, inset(icon, 4.), 4., &solid_paint(ink));
        }
        24.
    }
    fn cutout<'a>(&'a self, normal: &'a Color) -> &'a Color {
        match self.filled() {
            true => &self.skin.accent,
            false => normal,
        }
    }
    fn track(
        &self,
        canvas: &mut Canvas<impl Renderer>,
        area: Rect,
        part: &Part,
        ink: &Color,
    ) -> f32 {
        let track = self.style.track(area);
        let background = match self.filled() {
            true => ink.blend(self.skin.accent, 0.35),
            false => self.skin.background,
        };
        surface(canvas, track, 3., &solid_paint(&background));
        let progress = match (part.mark, part.fraction()) {
            (Mark::Loading(phase), _) => Rect {
                x: track.x + track.w * 0.7 * phase,
                w: track.w * 0.3,
                ..track
            },
            (_, None) => Rect {
                x: track.x + track.w * 0.3,
                w: track.w * 0.4,
                ..track
            },
            (_, Some(fraction)) => Rect {
                w: track.w * fraction,
                ..track
            },
        };
        surface(canvas, progress, 3., &solid_paint(ink));
        if matches!(part.mark, Mark::Slider(..)) {
            let knob = Rect {
                x: track.x + progress.w - 6.,
                y: track.y - 3.,
                w: 12.,
                h: 12.,
            };
            surface(canvas, knob, 6., &solid_paint(ink));
        }
        track.w + 2. * self.style.label_gutter
    }
}
fn image_key(part: &Part) -> Option<Key> {
    match (part.mark, part.intent) {
        (
            Mark::Link | Mark::Option | Mark::Menu | Mark::Tab | Mark::Radio(_) | Mark::Check(_),
            Some(crate::Intent::Choose(key)),
        ) => Some(key),
        _ => None,
    }
}

fn check(canvas: &mut Canvas<impl Renderer>, rect: Rect, value: Checkbox, color: &Color) -> f32 {
    let mut border = Path::new();
    border.rounded_rect(rect.x, rect.y, rect.w, rect.h, 3.);
    let mut pen = solid_paint(color);
    pen.set_line_width(2.);
    canvas.stroke_path(&border, &pen);
    let mut symbol = Path::new();
    match value {
        Checkbox::Checked => {
            symbol.move_to(rect.x + 3., rect.y + 8.);
            symbol.line_to(rect.x + 7., rect.y + 12.);
            symbol.line_to(rect.x + 13., rect.y + 4.);
        }
        Checkbox::Mixed => {
            symbol.move_to(rect.x + 3., rect.y + 8.);
            symbol.line_to(rect.x + 13., rect.y + 8.);
        }
        Checkbox::Unchecked => return 24.,
    }
    canvas.stroke_path(&symbol, &pen);
    24.
}
fn disclosure(canvas: &mut Canvas<impl Renderer>, rect: Rect, open: bool, color: &Color) -> f32 {
    let left = rect.x + rect.w.min(28.) * 0.5;
    let mid = rect.center().1;
    let mut arrow = Path::new();
    let points = match open {
        true => [(-5., -3.), (5., -3.), (0., 4.)],
        false => [(-3., -5.), (4., 0.), (-3., 5.)],
    };
    arrow.move_to(left + points[0].0, mid + points[0].1);
    for (dx, dy) in &points[1..] {
        arrow.line_to(left + dx, mid + dy);
    }
    arrow.close();
    canvas.fill_path(&arrow, &solid_paint(color));
    23.
}
fn text_style(mark: Mark, size: f32) -> (f32, Align) {
    match mark {
        Mark::Metric => (size * 22. / 15., Align::Center),
        Mark::Button | Mark::Tab | Mark::Icon | Mark::Badge | Mark::Text(Alignment::Center) => {
            (size, Align::Center)
        }
        Mark::Text(Alignment::End) => (size, Align::Right),
        _ => (size, Align::Left),
    }
}
