use crate::{
    Accordion, Alignment, Breadcrumbs, ContextMenu, Event, Field, FilterBuilder, Grid, Intent,
    Item, Key, Kind, LogViewer, Mark, Order, Pagination, Part, Predicate, Row, Severity, Table,
    Tone, Tree, Value, Widget,
};

impl Widget {
    pub fn table(key: Key, name: &str, headers: &[&str], table: &Table<'_>) -> Self {
        let mut view = Self::new(key, name, Kind::Group);
        view.push(
            headers
                .iter()
                .enumerate()
                .map(|(index, title)| header(title, index, table.ordering())),
        );
        for row in table.rows() {
            view.push(cells(*row, table.selected(), &[]));
        }
        view
    }
    pub fn grid(key: Key, name: &str, grid: &Grid<'_>) -> Self {
        let mut view = Self::new(key, name, Kind::Group);
        for row in grid.window() {
            view.push(cells(*row, grid.selected(), grid.widths()));
        }
        view.cursor = grid
            .window()
            .iter()
            .position(|row| Some(row.key) == grid.focused())
            .zip(grid.focused_cell())
            .map(|(index, (_, column))| index * grid.widths().len() + column);
        view
    }
    /// Additional branch columns become tree grid cells.
    pub fn tree(key: Key, name: &str, tree: &Tree<'_>) -> Self {
        let mut view = Self::new(key, name, Kind::Group);
        for branch in tree.visible() {
            let row = branch.row;
            let indent = tree_indent(tree, row.key, branch.depth);
            view.push(std::iter::once(indent).chain(cells(row, tree.selected(), &[])));
        }
        view.choose_cursor(tree.focused());
        view
    }
    pub fn details(key: Key, name: &str, items: &[(&str, Option<&str>)]) -> Self {
        let mut view = Self::new(key, name, Kind::Group);
        for &(label, value) in items {
            let text = match value {
                Some(text) if !text.is_empty() => text,
                _ => "—",
            };
            view.push([
                Part::new(label, Mark::Heading),
                Part::new(text, Mark::Text(Alignment::End)),
            ]);
        }
        view
    }
    pub fn log(key: Key, name: &str, log: &LogViewer, rows: usize) -> Self {
        let mut view = Self::new(key, name, Kind::Log);
        for (id, line) in log.window(rows) {
            view.push([Part::new(line, Mark::Cell)
                .action(Intent::Choose(id))
                .selected(log.selected() == Some(id))]);
        }
        let action = match log.following() {
            true => "Pause",
            false => "Resume",
        };
        view.line(Part::button(action, Intent::Follow(!log.following())))
    }
    pub fn timeline<'a>(
        key: Key,
        name: &str,
        events: impl IntoIterator<Item = &'a Event<'a>>,
    ) -> Self {
        let mut view = Self::new(key, name, Kind::Group);
        for event in events {
            let tone = match event.severity {
                Severity::Info => Tone::Accent,
                Severity::Warning => Tone::Warning,
                Severity::Error => Tone::Error,
            };
            let text = format!(
                "{} · {:?} · {}",
                event.timestamp, event.severity, event.category
            );
            view.push([
                Part::new(text, Mark::Badge)
                    .tone(tone)
                    .action(Intent::Choose(event.key)),
                Part::new(event.details, Mark::Cell).action(Intent::Choose(event.key)),
            ]);
        }
        view
    }
    pub fn pagination(key: Key, name: &str, pages: &Pagination) -> Self {
        let mut view = Self::new(key, name, Kind::Group);
        let index = pages.index();
        let count = pages.pages();
        let current = (index + 1).min(count);
        view.push([
            Part::button("Prev", Intent::Page(index.saturating_sub(1))).disabled(index == 0),
            Part::new(
                format!("{current} / {count}"),
                Mark::Text(Alignment::Center),
            ),
            Part::button("Next", Intent::Page(index + 1)).disabled(current == count),
        ]);
        view
    }
    pub fn filter_builder(key: Key, name: &str, fields: &[&str], filter: &FilterBuilder) -> Self {
        let mut view = Self::new(key, name, Kind::Group);
        for clause in filter.clauses() {
            view.push([
                Part::text(predicate(fields, clause)).weight(1.75),
                Part::button("Remove", Intent::Remove(clause.key)),
            ]);
        }
        view.line(Part::button("+ Add filter", Intent::Add))
    }
    pub fn breadcrumbs(key: Key, name: &str, path: &Breadcrumbs<'_>) -> Self {
        let mut view = Self::new(key, name, Kind::Group);
        let (_, items) = path.layout(f32::INFINITY, |_| 0.);
        view.push(items.iter().map(|item| crumb(path, *item)));
        view
    }
    pub fn menu(key: Key, name: &str, menu: &ContextMenu<'_>) -> Self {
        let mut view = Self::new(key, name, Kind::Group);
        for entry in menu.entries() {
            view.push([Part::new(entry.name, Mark::Menu)
                .action(Intent::Choose(entry.key))
                .disabled(!entry.focusable())]);
        }
        view
    }
    pub fn accordion(key: Key, name: &str, items: &[(Item<'_>, &str)], model: &Accordion) -> Self {
        let mut view = Self::new(key, name, Kind::Group);
        for (item, body) in items {
            let expanded = model.expanded(item.key);
            view.push([Part::new(item.name, Mark::Disclosure(expanded))
                .action(Intent::Expand(item.key))
                .disabled(!item.enabled)]);
            if expanded {
                view.push([Part::text(*body)]);
            }
        }
        view
    }
}

fn crumb(path: &Breadcrumbs<'_>, item: Item<'_>) -> Part {
    match path.current() {
        Some(last) if last.key == item.key => Part::new(item.name, Mark::Heading),
        _ => Part::new(format!("{} ›", item.name), Mark::Link)
            .disabled(!item.enabled)
            .action(Intent::Choose(item.key)),
    }
}
fn cells<'a>(
    row: Row<'a>,
    selected: Option<Key>,
    widths: &'a [f32],
) -> impl Iterator<Item = Part> + 'a {
    let count = match widths.is_empty() {
        true => row.cells.len().max(1),
        false => widths.len(),
    };
    (0..count).map(move |index| {
        let text = match row.cells.get(index) {
            Some(&text) => text,
            None => "—",
        };
        let width = match widths.get(index) {
            Some(&width) => width,
            None => 1.,
        };
        Part::new(text, Mark::Cell)
            .selected(selected == Some(row.key))
            .weight(width)
            .action(Intent::Choose(row.key))
    })
}
fn tree_indent(tree: &Tree<'_>, key: Key, depth: usize) -> Part {
    let part = match tree.has_children(key) {
        true => Part::new("", Mark::Disclosure(tree.expanded(key))).action(Intent::Expand(key)),
        false => Part::text(""),
    };
    part.depth(depth).weight(0.16 + depth.min(8) as f32 * 0.10)
}
fn header(title: &str, index: usize, order: Option<(usize, Order)>) -> Part {
    let arrow = match order {
        Some((id, Order::Ascending)) if id == index => " ↑",
        Some((id, Order::Descending)) if id == index => " ↓",
        _ => "",
    };
    Part::new(format!("{title}{arrow}"), Mark::Heading).action(Intent::Sort(index))
}
fn predicate(fields: &[&str], clause: &Predicate) -> String {
    let index = match clause.field {
        Field::Number(i) | Field::Boolean(i) | Field::Text(i) => i,
    };
    let name = match fields.get(index) {
        Some(&name) => name,
        None => "Field",
    };
    let value = match &clause.value {
        Value::Number(number) => number.to_string(),
        Value::Boolean(flag) => flag.to_string(),
        Value::Text(text) => text.to_string(),
    };
    let operator = match clause.operator {
        crate::Operator::Equal => "=",
        crate::Operator::Greater => ">",
        crate::Operator::Less => "<",
        crate::Operator::Contains => "contains",
    };
    format!("{name} {operator} {value}")
}
