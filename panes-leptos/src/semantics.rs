use crate::RowKey;
use panes_widgets::{Intent, Kind, Mark, Order, Part, Structure, Widget};

pub fn role(w: &Widget) -> &'static str {
    match (w.structure, w.kind, w.parts().next().map(|p| p.mark)) {
        (Structure::Grid { .. }, _, _) => "grid",
        (Structure::Table(_), _, _) => "table",
        (Structure::TreeGrid, _, _) => "treegrid",
        (_, Kind::Dialog, _) => "dialog",
        (_, Kind::Log, _) => "log",
        (_, Kind::Status, _) => "status",
        (_, Kind::Tooltip, _) => "tooltip",
        (_, _, Some(Mark::Tab)) => "tablist",
        (_, _, Some(Mark::Radio(_))) => "radiogroup",
        _ => "group",
    }
}
pub fn cell_role(s: Structure, p: &Part) -> Option<&'static str> {
    match (s, p.mark) {
        (Structure::Table(_), Mark::Heading) => Some("columnheader"),
        (Structure::Table(_), _) => Some("cell"),
        (Structure::Plain, _) => None,
        _ => Some("gridcell"),
    }
}
pub fn sort(s: Structure, column: usize) -> Option<&'static str> {
    match s {
        Structure::Table(Some((i, Order::Ascending))) if column == i => Some("ascending"),
        Structure::Table(Some((i, Order::Descending))) if column == i => Some("descending"),
        _ => None,
    }
}
pub fn key(row: RowKey) -> Option<String> {
    match row {
        RowKey::Choice(id) | RowKey::Removal(id) | RowKey::Expansion(id) => Some(id.to_string()),
        RowKey::Position(_) => None,
    }
}
pub fn button_name(p: &Part, w: &Widget) -> Option<String> {
    match (&p.accessible_name, p.mark, p.intent) {
        (Some(label), _, _) => Some(label.to_string()),
        (_, Mark::Icon, _) => Some(w.name.to_string()),
        (_, Mark::Disclosure(_), Some(Intent::Open)) => Some(format!("{} {}", w.name, p.text)),
        _ => None,
    }
}
#[derive(Default)]
pub(crate) struct Metadata {
    pub level: Option<String>,
    pub expanded: Option<String>,
    pub selected: Option<String>,
    pub index: Option<String>,
}
pub(crate) fn row_metadata(w: &Widget, key: RowKey) -> Metadata {
    let (index, row) = match crate::identity::lookup(w, key) {
        Some(r) => r,
        None => return Metadata::default(),
    };
    let mut data = Metadata::default();
    if let Structure::Grid { first, .. } = w.structure {
        data.index = Some((first + index + 1).to_string())
    }
    if matches!(w.structure, Structure::Grid { .. } | Structure::TreeGrid) {
        data.selected = Some(row.iter().any(|p| p.selected).to_string())
    }
    if w.structure == Structure::TreeGrid {
        data.level = Some((row[0].depth + 1).to_string())
    }
    if let Mark::Disclosure(open) = row[0].mark {
        data.expanded = Some(open.to_string())
    }
    data
}
