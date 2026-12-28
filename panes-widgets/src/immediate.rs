use crate::fitting::{fit_infallible, value_width};
use crate::{Alignment, Checkbox, Intent, Key, Mark, Part, State, Tone, Widget};
use egui::{Align, Button, Label, Rect, Response, RichText, TextEdit, Ui, UiBuilder};
use panes::PanelId;
use panes_egui::EguiFrame;

/// Hosts retain edits. The text can be sensitive and is deliberately excluded from diagnostics.
pub struct EguiEvent {
    pub key: Key,
    pub intent: Intent,
    pub text: Option<String>,
}

/// Draw in local UI coordinates. Egui handles keyboard, pointer, editing and focus.
pub fn render_egui<'a>(
    frame: &EguiFrame<'_>,
    ui: &mut Ui,
    mut lookup: impl FnMut(PanelId) -> Option<&'a Widget>,
) -> Vec<EguiEvent> {
    let origin = ui.max_rect().min.to_vec2();
    frame
        .panels()
        .filter_map(|panel| lookup(panel.id)?.show_egui(ui, panel.rect.translate(origin)))
        .collect()
}

impl Widget {
    pub fn show_egui(&self, ui: &mut Ui, rect: Rect) -> Option<EguiEvent> {
        let area = panes::Rect {
            x: rect.left(),
            y: rect.top(),
            w: rect.width(),
            h: rect.height(),
        };
        let mut event = None;
        for (index, (bounds, part)) in self.layout(area).enumerate() {
            let target = Rect::from_min_size(
                egui::pos2(bounds.x, bounds.y),
                egui::vec2(bounds.w, bounds.h),
            );
            let salt = match (self.structure, part.intent) {
                (crate::Structure::Grid { .. }, Some(Intent::Choose(key))) => {
                    (Some(key), index % self.lines[0].len())
                }
                _ => (None, index),
            };
            let child = UiBuilder::new().id_salt((self.key, salt)).max_rect(target);
            let mut cell = ui.new_child(child);
            cell.set_clip_rect(ui.clip_rect().intersect(target));
            let response = self.show_part(&mut cell, part);
            event = response.or(event);
        }
        event
    }

    fn show_part(&self, ui: &mut Ui, part: &Part) -> Option<EguiEvent> {
        if !self.enabled() || part.disabled {
            ui.disable();
        }
        let mut intent = self.intent(part);
        let mut edit = None;
        let draft = match &self.password {
            Some(secret) => secret.as_ref(),
            None => part.text.as_ref(),
        };
        let response = match part.mark {
            Mark::Field | Mark::Password | Mark::Number | Mark::Multiline | Mark::Date => {
                editor(ui, part, draft, &mut edit)
            }
            Mark::Slider(scale, mut value) => {
                let (min, max, step) = scale.bounds();
                let response = ui.add(
                    egui::Slider::new(&mut value, min..=max)
                        .step_by(step as f64)
                        .text(self.name.as_ref()),
                );
                intent = intent.map(|_| Intent::Set(value));
                response
            }
            _ => paint(ui, part, self.state),
        };
        if let Some(name) = &part.accessible_name {
            response.widget_info(|| {
                egui::WidgetInfo::labeled(egui::Role::Button, response.enabled(), name.as_ref())
            });
        }
        let changed = match part.mark {
            Mark::Slider(..)
            | Mark::Field
            | Mark::Password
            | Mark::Multiline
            | Mark::Number
            | Mark::Date => response.changed(),
            _ => response.clicked(),
        };
        if !changed {
            return None;
        }
        Some(EguiEvent {
            key: self.key,
            intent: intent?,
            text: edit,
        })
    }
}

fn editor(ui: &mut Ui, part: &Part, draft: &str, edit: &mut Option<String>) -> Response {
    let mut text = draft.to_owned();
    let field = match part.mark {
        Mark::Multiline => TextEdit::multiline(&mut text),
        Mark::Password => TextEdit::singleline(&mut text).password(true),
        _ => TextEdit::singleline(&mut text),
    };
    let response = ui.add_sized(ui.available_size(), field);
    *edit = response.changed().then_some(text);
    response
}

fn paint(ui: &mut Ui, part: &Part, state: State) -> Response {
    if let Some(value) = part.value.as_deref().filter(|s| !s.is_empty()) {
        return choice_pair(ui, part, state, value);
    }
    if part.tone != Tone::Neutral {
        ui.visuals_mut().override_text_color = Some(ink(ui, part, state));
    }
    let label = part.text.as_ref();
    match part.mark {
        Mark::Check(value) => {
            let mut check = value == Checkbox::Checked;
            ui.add(egui::Checkbox::new(&mut check, label).indeterminate(value == Checkbox::Mixed))
        }
        Mark::Switch(mut on) => ui.toggle_value(&mut on, label),
        Mark::Radio(selected) => ui.radio(selected, label),
        Mark::Progress(Some(f)) => ui.add(egui::ProgressBar::new(f).text(label)),
        Mark::Progress(None) => ui.add(egui::ProgressBar::new(0.4).animate(true).text(label)),
        Mark::Loading(phase) => ui.add(egui::ProgressBar::new(phase).text(label)),
        Mark::Tab | Mark::Option | Mark::Cell | Mark::Menu => {
            ui.selectable_label(part.selected, label)
        }
        Mark::Link => ui.link(label),
        Mark::Disclosure(true) => ui.button(format!("▾ {label}")),
        Mark::Disclosure(false) => ui.button(format!("▸ {label}")),
        Mark::Text(align) => ui.add(Label::new(label).halign(alignment(align)).wrap()),
        _ => styled(ui, part, state),
    }
}

fn choice_text(
    ui: &Ui,
    part: &Part,
    state: State,
    value: &str,
) -> (RichText, egui::Atom<'static>, RichText) {
    let spacing = ui.spacing();
    let mark = match part.mark {
        Mark::Radio(_) | Mark::Check(_) => spacing.icon_width + spacing.icon_spacing,
        _ => 0.,
    };
    let available =
        (ui.available_width() - mark - 2. * (spacing.button_padding.x + spacing.item_spacing.x))
            .max(0.);
    let font = egui::TextStyle::Button.resolve(ui.style());
    let color = ink(ui, part, state);
    let measure = |s: &str| {
        ui.painter()
            .layout_no_wrap(s.to_owned(), font.clone(), color)
            .size()
            .x
    };
    let width = value_width(available, measure(&part.text), measure(value));
    let text = |s: &str, limit| RichText::new(fit_infallible(s, limit, measure)).color(color);
    (
        text(&part.text, available - width),
        egui::Atom::grow(),
        text(value, width),
    )
}

fn choice_pair(ui: &mut Ui, part: &Part, state: State, value: &str) -> Response {
    let size = ui.available_size();
    let atoms = choice_text(ui, part, state, value);
    let (response, role, selected) = match part.mark {
        Mark::Radio(on) => (
            ui.add_sized(size, egui::RadioButton::new(on, atoms)),
            egui::Role::RadioButton,
            on,
        ),
        Mark::Check(check) => {
            let mut on = check == Checkbox::Checked;
            let response = ui.add_sized(size, egui::Checkbox::new(&mut on, atoms));
            (response, egui::Role::CheckBox, on)
        }
        _ => (
            ui.add_sized(size, Button::selectable(part.selected, atoms)),
            egui::Role::Button,
            part.selected,
        ),
    };
    response.widget_info(|| {
        let mut info = egui::WidgetInfo::selected(role, response.enabled(), selected, &part.text);
        info.current_text_value = Some(value.to_owned());
        info
    });
    response
}
fn alignment(align: Alignment) -> Align {
    match align {
        Alignment::Start => Align::Min,
        Alignment::Center => Align::Center,
        Alignment::End => Align::Max,
    }
}
fn ink(ui: &Ui, part: &Part, state: State) -> egui::Color32 {
    let visuals = ui.visuals();
    match (state, part.tone) {
        (State::Invalid, _) | (_, Tone::Error) => visuals.error_fg_color,
        (_, Tone::Warning) => visuals.warn_fg_color,
        (_, Tone::Success) => egui::Color32::from_rgb(40, 158, 116),
        (_, Tone::Accent) => visuals.hyperlink_color,
        _ => visuals.text_color(),
    }
}
fn styled(ui: &mut Ui, part: &Part, state: State) -> Response {
    let text = RichText::new(part.text.as_ref()).color(ink(ui, part, state));
    match part.mark {
        Mark::Metric => ui.label(text.heading()),
        Mark::Badge | Mark::Heading if part.intent.is_none() => ui.label(text.strong()),
        _ => ui.add_sized(ui.available_size(), Button::new(text).truncate()),
    }
}
