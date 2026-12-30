use crate::{Direction, GridAction, GridEvent, GridFrame, GridTile, Input, Motion, Tone};
use egui::{Align2, Key, Rect, Sense, TextStyle, Ui};

fn bounds(area: panes::Rect) -> Rect {
    Rect::from_min_size(egui::pos2(area.x, area.y), egui::vec2(area.w, area.h))
}
impl GridFrame {
    /// A single tab stop per pane. Logical cell focus lives in VirtualGrid.
    pub fn show_egui(&self, ui: &mut Ui) -> Option<GridEvent> {
        let area = bounds(self.bounds);
        let response = ui.interact(
            area,
            ui.make_persistent_id(("virtual-grid", self.key)),
            Sense::click(),
        );
        ui.painter().rect_filled(area, 0., ui.visuals().panel_fill);
        self.tiles().for_each(|tile| tile.paint(ui));
        if !response.enabled() {
            return None;
        }
        if response.clicked()
            && let Some(point) = response.interact_pointer_pos()
        {
            response.request_focus();
            return self.input(Input::Pointer(point.x, point.y));
        }
        if response.has_focus()
            && let Some(action) = self.keyboard(ui, response.id)
        {
            return Some(self.event(action));
        }
        if response.hovered() {
            return ui
                .input(|input| input.events.iter().find_map(wheel))
                .map(|action| self.event(action));
        }
        None
    }
    fn keyboard(&self, ui: &mut Ui, id: egui::Id) -> Option<GridAction> {
        ui.memory_mut(|memory| {
            memory.set_focus_lock_filter(
                id,
                egui::EventFilter {
                    horizontal_arrows: true,
                    vertical_arrows: true,
                    ..Default::default()
                },
            )
        });
        ui.input_mut(|input| {
            let modifiers = input.modifiers;
            let key = input.events.iter().find_map(|event| match event {
                egui::Event::Key {
                    key, pressed: true, ..
                } => Some(*key),
                _ => None,
            })?;
            let action = match key {
                Key::Enter | Key::Space => GridAction::Activate(self.active?),
                _ => GridAction::Navigate(key_motion(key, modifiers.command)?),
            };
            input.consume_key(modifiers, key).then_some(action)
        })
    }
}

fn key_motion(key: Key, command: bool) -> Option<Motion> {
    match (key, command) {
        (Key::Home, true) => Some(Motion::First),
        (Key::End, true) => Some(Motion::Last),
        (Key::Home, false) => Some(Motion::Home),
        (Key::End, false) => Some(Motion::End),
        (Key::ArrowLeft, false) => Some(Motion::Step(Direction::Left)),
        (Key::ArrowRight, false) => Some(Motion::Step(Direction::Right)),
        (Key::ArrowUp, false) => Some(Motion::Step(Direction::Up)),
        (Key::ArrowDown, false) => Some(Motion::Step(Direction::Down)),
        (Key::PageUp, false) => Some(Motion::PageUp),
        (Key::PageDown, false) => Some(Motion::PageDown),
        _ => None,
    }
}
fn wheel(event: &egui::Event) -> Option<GridAction> {
    match event {
        egui::Event::MouseWheel {
            delta, modifiers, ..
        } if !modifiers.command && !modifiers.ctrl => Some(GridAction::Scroll {
            rows: step(delta.y),
            columns: step(delta.x),
        }),
        _ => None,
    }
}
fn step(delta: f32) -> isize {
    match delta {
        0. => 0,
        _ => -delta.signum() as isize,
    }
}
impl GridTile {
    fn paint(&self, ui: &Ui) {
        let area = bounds(self.item.bounds);
        let painter = ui.painter_at(area);
        let visuals = ui.visuals();
        let ink = match self.label.tone {
            Tone::Neutral => visuals.text_color(),
            Tone::Accent => visuals.hyperlink_color,
            Tone::Error => visuals.error_fg_color,
            Tone::Warning => visuals.warn_fg_color,
            Tone::Success => visuals.strong_text_color(),
        };
        let (fill, text) = match (self.focused, self.selected, self.cell()) {
            (true, ..) => (visuals.selection.bg_fill, visuals.selection.stroke.color),
            (_, true, _) | (_, _, None) => (visuals.faint_bg_color, ink),
            _ => (visuals.panel_fill, ink),
        };
        painter.rect_filled(area, 0., fill);
        painter.text(
            area.center(),
            Align2::CENTER_CENTER,
            &self.label.text,
            TextStyle::Body.resolve(ui.style()),
            text,
        );
    }
}
