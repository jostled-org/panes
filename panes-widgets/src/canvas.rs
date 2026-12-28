use crate::{
    Alignment, Checkbox, Mark, Part, Skin, State, Tone, Typeface, Widget, focus_frame, surface,
};
use femtovg::{Align, Canvas, ErrorKind, Path, Renderer};
use palette_core::{Color, femtovg::solid_paint};
use panes::{PanelId, Rect};
use panes_femtovg::{Clip, FemtoVgFrame, with_clip};

pub fn render_canvas<'a>(
    frame: &FemtoVgFrame<'_>,
    canvas: &mut Canvas<impl Renderer>,
    face: Typeface,
    skin: &Skin,
    mut lookup: impl FnMut(PanelId) -> Option<&'a Widget>,
) -> Result<(), ErrorKind> {
    for panel in frame.panels() {
        if let Some(view) = lookup(panel.id) {
            view.draw(canvas, *panel.rect, face, skin)?;
        }
    }
    Ok(())
}

impl Widget {
    /// Route a logical canvas event, using the slider's painted track for dragging.
    pub fn canvas_input(&self, area: Rect, input: crate::Input) -> Option<crate::Intent> {
        match input {
            crate::Input::Touch(x, y) | crate::Input::Pointer(x, y)
                if self.kind == crate::Kind::Slider && area.contains(x, y) =>
            {
                let track = bar_bounds(inset(area, padding(self.focused)));
                self.slider_model()?.drag(track, x).map(crate::Intent::Set)
            }
            _ => self.input(area, input),
        }
    }
    pub fn draw(
        &self,
        canvas: &mut Canvas<impl Renderer>,
        area: Rect,
        face: Typeface,
        skin: &Skin,
    ) -> Result<(), ErrorKind> {
        let cursor = self.cursor();
        for (index, (bounds, part)) in self.layout(area).enumerate() {
            let paint = CellPaint {
                face,
                skin,
                state: self.state,
                focused: self.focused && cursor == Some(index),
            };
            paint.draw(canvas, bounds, part)?;
        }
        Ok(())
    }
}

struct CellPaint<'a> {
    face: Typeface,
    skin: &'a Skin,
    state: State,
    focused: bool,
}

impl CellPaint<'_> {
    fn draw(
        &self,
        canvas: &mut Canvas<impl Renderer>,
        bounds: Rect,
        part: &Part,
    ) -> Result<(), ErrorKind> {
        if bounds.w <= 0. || bounds.h <= 0. {
            return Ok(());
        }
        with_clip(canvas, &bounds, Clip::Rect, |canvas| {
            let area = inset(
                Rect {
                    x: 0.,
                    y: 0.,
                    ..bounds
                },
                padding(self.focused),
            );
            self.paint(canvas, area, part)
        })
    }
    fn paint(
        &self,
        canvas: &mut Canvas<impl Renderer>,
        area: Rect,
        part: &Part,
    ) -> Result<(), ErrorKind> {
        let skin = self.skin;
        let state = match part.disabled {
            true => State::Disabled,
            false => self.state,
        };
        let tone = match part.mark {
            Mark::Link | Mark::Button | Mark::Icon => Tone::Accent,
            _ if part.selected => Tone::Accent,
            _ => part.tone,
        };
        let color = skin.ink(tone, state);
        if !matches!(part.mark, Mark::Text(_) | Mark::Metric) {
            surface(canvas, area, 6., &solid_paint(&skin.surface));
        }
        if part.selected {
            surface(canvas, Rect { w: 3., ..area }, 1., &solid_paint(color));
        }
        if self.focused {
            focus_frame(canvas, area, 6., 2., &skin.accent, &skin.background);
        }
        let space = self.adornment(canvas, area, part, color);
        let label = Rect {
            x: area.x + space + 6.,
            w: (area.w - space - 12.).max(0.),
            ..area
        };
        let (size, align) = style(part.mark);
        if matches!(part.mark, Mark::Multiline) {
            return self.multiline(canvas, label, part, color);
        }
        let face = match part.mark {
            Mark::Metric => self.face.with_weight(600.).with_tabular_digits(),
            Mark::Heading | Mark::Button => self.face.with_weight(600.),
            _ => self.face,
        };
        face.label(canvas, label, &part.text, size, align, color)?;
        Ok(())
    }
    fn multiline(
        &self,
        canvas: &mut Canvas<impl Renderer>,
        rect: Rect,
        part: &Part,
        color: &Color,
    ) -> Result<(), ErrorKind> {
        let lines = crate::label::wrap(&part.text, rect.w, true, |s| {
            self.face.width(canvas, s, 15.)
        })?;
        let height = self.face.line_height(15.);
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
                .label(canvas, row, line, 15., Align::Left, color)?;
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
        let mid = rect.center().1;
        let icon = Rect {
            x: rect.x + 7.,
            y: mid - 8.,
            w: 16.,
            h: 16.,
        };
        let ink = self.skin.ink(Tone::Accent, self.state);
        match part.mark {
            Mark::Check(value) => check(canvas, icon, value, ink),
            Mark::Switch(on) => self.switch(canvas, icon, on, ink),
            Mark::Radio(on) => self.radio(canvas, icon, on, ink),
            Mark::Disclosure(expanded) => disclosure(canvas, rect, expanded, color),
            Mark::Slider(..) | Mark::Progress(_) | Mark::Loading(_) => {
                self.track(canvas, rect, part, ink)
            }
            _ => 0.,
        }
    }
    fn switch(&self, canvas: &mut Canvas<impl Renderer>, icon: Rect, on: bool, ink: &Color) -> f32 {
        let (track, left) = match on {
            true => (ink, 15.),
            false => (&self.skin.muted, 2.),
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
            &solid_paint(&self.skin.background),
        );
        37.
    }
    fn radio(&self, canvas: &mut Canvas<impl Renderer>, icon: Rect, on: bool, ink: &Color) -> f32 {
        surface(canvas, icon, 8., &solid_paint(ink));
        surface(
            canvas,
            inset(icon, 2.),
            6.,
            &solid_paint(&self.skin.surface),
        );
        if on {
            surface(canvas, inset(icon, 4.), 4., &solid_paint(ink));
        }
        24.
    }
    fn track(
        &self,
        canvas: &mut Canvas<impl Renderer>,
        area: Rect,
        part: &Part,
        ink: &Color,
    ) -> f32 {
        let track = bar_bounds(area);
        surface(canvas, track, 3., &solid_paint(&self.skin.background));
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
        track.w + 12.
    }
}
fn padding(focused: bool) -> f32 {
    match focused {
        true => 5.,
        false => 1.,
    }
}
fn bar_bounds(area: Rect) -> Rect {
    Rect {
        x: area.x + 8.,
        y: area.center().1 - 3.,
        w: (area.w * 0.65 - 12.).max(0.),
        h: 6.,
    }
}
fn inset(area: Rect, pad: f32) -> Rect {
    Rect {
        x: area.x + pad,
        y: area.y + pad,
        w: (area.w - 2. * pad).max(0.),
        h: (area.h - 2. * pad).max(0.),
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
fn style(mark: Mark) -> (f32, Align) {
    match mark {
        Mark::Metric => (22., Align::Center),
        Mark::Button | Mark::Tab | Mark::Icon | Mark::Badge | Mark::Text(Alignment::Center) => {
            (15., Align::Center)
        }
        Mark::Text(Alignment::End) => (15., Align::Right),
        _ => (15., Align::Left),
    }
}
