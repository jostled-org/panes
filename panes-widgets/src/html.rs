use crate::{Alignment, Checkbox, Kind, Mark, Part, State, Widget};
use crate::{Intent, Order, Structure};
use std::fmt::Write;

pub const WIDGET_CSS: &str = include_str!("widgets.css");
pub const WIDGET_JS: &str = include_str!("widgets.js");

pub(crate) fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

impl Widget {
    /// Decode a part index and value from bindWidgets. Edit text stays with the host.
    pub fn web_action(
        &self,
        index: usize,
        value: &str,
    ) -> Result<Option<crate::Intent>, crate::ControlError> {
        match self.action(index) {
            Some(crate::Intent::Set(_)) => {
                let next = value
                    .parse()
                    .map_err(|_| crate::ControlError::InvalidValue)?;
                let mut slider = self
                    .slider_model()
                    .ok_or(crate::ControlError::InvalidRange)?;
                Ok(slider.set(next)?.map(crate::Intent::Set))
            }
            intent => Ok(intent),
        }
    }
    pub fn html(&self) -> String {
        let name = escape(&self.name);
        let extra = match self.state {
            State::Disabled => " aria-disabled=\"true\"",
            State::Busy => " aria-busy=\"true\"",
            State::Invalid => " aria-invalid=\"true\"",
            _ => "",
        };
        let role = match self.kind {
            Kind::Dialog => "dialog",
            Kind::Status => "status",
            Kind::Log => "log",
            Kind::Tooltip => "tooltip",
            _ if matches!(self.parts().next().map(|p| p.mark), Some(Mark::Tab)) => "tablist",
            _ if matches!(self.parts().next().map(|p| p.mark), Some(Mark::Radio(_))) => {
                "radiogroup"
            }
            _ => "group",
        };
        let (role, collection) = match self.structure {
            Structure::Table(_) => ("table", String::new()),
            Structure::TreeGrid => ("treegrid", String::new()),
            Structure::Grid { total, .. } => ("grid", format!(" aria-rowcount=\"{total}\"")),
            Structure::Plain => (role, String::new()),
        };
        let mut output = format!(
            "<div data-widget=\"{}\" role=\"{role}\" aria-label=\"{name}\"{extra}{collection}>",
            self.key
        );
        let mut index = 0;
        for (i, row) in self.rows().enumerate() {
            let attrs = row_attrs(self.structure, i, row);
            write!(output, "<div class=\"pw-row\"{attrs}>").ok();
            for part in row {
                self.element(&mut output, part, index, &name);
                index += 1;
            }
            output.push_str("</div>");
        }
        output.push_str("</div>");
        output
    }
    fn element(&self, html: &mut String, part: &Part, index: usize, name: &str) {
        let mut attrs = format!("data-part=\"{index}\"");
        let text = caption(part, &mut attrs);
        match self.state {
            State::ReadOnly if part.intent == Some(crate::Intent::Edit) => {
                attrs.push_str(" readonly")
            }
            _ if !self.enabled() || part.disabled => attrs.push_str(" disabled"),
            _ => {}
        }
        let semantics = cell_attrs(self.structure, part);
        write!(html,"<div class=\"pw-cell\"{semantics} data-tone=\"{:?}\" data-selected=\"{}\" style=\"flex-grow:{}\">",part.tone,part.selected,part.weight).ok();
        let element = match part.mark {
            Mark::Field | Mark::Password | Mark::Number | Mark::Date | Mark::Multiline => {
                field(part.mark, &attrs, name, &text)
            }
            Mark::Check(value) => check(value, &attrs, &text),
            Mark::Radio(on) => format!(
                "<label><input type=\"radio\" name=\"pw-{}\" {attrs}{}>{text}</label>",
                self.key,
                checked(on)
            ),
            Mark::Switch(on) => format!(
                "<label><input type=\"checkbox\" role=\"switch\" {attrs}{}>{text}</label>",
                checked(on)
            ),
            Mark::Slider(scale, value) => {
                let (min, max, step) = scale.bounds();
                format!(
                    "<input type=\"range\" {attrs} aria-label=\"{name}\" min=\"{min}\" max=\"{max}\" step=\"{step}\" value=\"{value}\"><output>{value}</output>"
                )
            }
            Mark::Progress(Some(f)) => format!(
                "<progress aria-label=\"{name}\" max=\"1\" value=\"{f}\"></progress><span>{text}</span>"
            ),
            Mark::Progress(None) => {
                format!("<progress aria-label=\"{name}\"></progress><span>{text}</span>")
            }
            Mark::Loading(phase) => format!(
                "<span class=\"pw-spinner\" style=\"transform:rotate({phase}turn)\"></span><span>{text}</span>"
            ),
            Mark::Metric => format!("<output class=\"pw-metric\">{text}</output>"),
            Mark::Text(align) => format!(
                "<span style=\"text-align:{}\">{text}</span>",
                align_name(align)
            ),
            Mark::Badge if part.intent.is_none() => {
                format!("<strong class=\"pw-badge\">{text}</strong>")
            }
            Mark::Heading if part.intent.is_none() => format!("<strong>{text}</strong>"),
            _ => button(part, &attrs, name, &text),
        };
        html.push_str(&element);
        html.push_str("</div>");
    }
}
fn caption(part: &Part, attrs: &mut String) -> String {
    let text = escape(&part.text);
    let value = match &part.value {
        Some(value) if !value.is_empty() => escape(value),
        _ => return text,
    };
    write!(attrs, " aria-label=\"{text}\" aria-description=\"{value}\"").ok();
    format!(
        "<span class=\"pw-pair\"><span>{text}</span><span aria-hidden=\"true\">{value}</span></span>"
    )
}
fn align_name(align: Alignment) -> &'static str {
    match align {
        Alignment::Start => "start",
        Alignment::Center => "center",
        Alignment::End => "end",
    }
}
fn field(mark: Mark, attrs: &str, name: &str, text: &str) -> String {
    let props = format!("{attrs} aria-label=\"{name}\"");
    match mark {
        Mark::Password => format!("<input type=\"password\" {props} placeholder=\"{text}\">"),
        Mark::Multiline => format!("<textarea {props}>{text}</textarea>"),
        Mark::Number => {
            format!("<input type=\"text\" inputmode=\"decimal\" {props} value=\"{text}\">")
        }
        Mark::Date => format!(
            "<input type=\"text\" {props} value=\"{text}\" title=\"RFC 3339 with UTC offset\">"
        ),
        _ => format!("<input type=\"text\" {props} value=\"{text}\">"),
    }
}
fn checked(on: bool) -> &'static str {
    match on {
        true => " checked",
        false => "",
    }
}
fn check(value: Checkbox, attrs: &str, text: &str) -> String {
    let state = match value {
        Checkbox::Mixed => " aria-checked=\"mixed\"",
        _ => checked(value == Checkbox::Checked),
    };
    format!("<label><input type=\"checkbox\" {attrs}{state}>{text}</label>")
}
fn button(part: &Part, attrs: &str, name: &str, text: &str) -> String {
    let extra = match part.mark {
        Mark::Icon => format!("aria-label=\"{name}\""),
        Mark::Tab => format!("role=\"tab\" aria-selected=\"{}\"", part.selected),
        Mark::Disclosure(open) => disclosure(part, open, name, text),
        Mark::Cell | Mark::Link | Mark::Option => format!("aria-pressed=\"{}\"", part.selected),
        _ => String::new(),
    };
    format!("<button type=\"button\" {attrs} {extra}>{text}</button>")
}
fn disclosure(part: &Part, open: bool, name: &str, text: &str) -> String {
    let label = match &part.accessible_name {
        Some(label) => escape(label),
        None => format!("{name} {text}"),
    };
    format!("aria-label=\"{label}\" aria-expanded=\"{open}\"")
}

fn row_attrs(structure: Structure, index: usize, row: &[Part]) -> String {
    let mut attrs = match structure {
        Structure::Plain => return String::new(),
        Structure::Table(_) => " role=\"row\"".to_owned(),
        Structure::Grid { first, .. } => {
            format!(" role=\"row\" aria-rowindex=\"{}\"", first + index + 1)
        }
        Structure::TreeGrid => format!(" role=\"row\" aria-level=\"{}\"", row[0].depth + 1),
    };
    if let Some(Intent::Choose(key)) = row.last().and_then(|p| p.intent) {
        write!(attrs, " data-row-key=\"{key}\"").ok();
    }
    if matches!(structure, Structure::Grid { .. } | Structure::TreeGrid) {
        write!(
            attrs,
            " aria-selected=\"{}\"",
            row.iter().any(|p| p.selected)
        )
        .ok();
    }
    if let Mark::Disclosure(open) = row[0].mark {
        write!(attrs, " aria-expanded=\"{open}\"").ok();
    }
    attrs
}
fn cell_attrs(structure: Structure, part: &Part) -> String {
    match (structure, part.mark) {
        (Structure::Plain, _) => String::new(),
        (Structure::Table(order), Mark::Heading) => header_attrs(order, part.intent),
        (Structure::Table(_), _) => " role=\"cell\"".to_owned(),
        _ => " role=\"gridcell\"".to_owned(),
    }
}
fn header_attrs(order: Option<(usize, Order)>, intent: Option<Intent>) -> String {
    let sort = match (order, intent) {
        (Some((i, Order::Ascending)), Some(Intent::Sort(j))) if i == j => {
            " aria-sort=\"ascending\""
        }
        (Some((i, Order::Descending)), Some(Intent::Sort(j))) if i == j => {
            " aria-sort=\"descending\""
        }
        _ => "",
    };
    format!(" role=\"columnheader\"{sort}")
}
