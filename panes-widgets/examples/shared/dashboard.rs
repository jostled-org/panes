use panes::{Layout, Rect};
use panes_widgets::{
    ControlError, Focus, Input, Key, Kind, Metric, Node, Overlay, Row, Table, place,
};
use thiserror::Error;

const INITIAL: [Row; 3] = [
    Row::new(10, &["North", "18 ms"]),
    Row::new(11, &["South", "36 ms"]),
    Row::new(12, &["East", "45 ms"]),
];
const UPDATED: [Row; 3] = [INITIAL[2], Row::new(10, &["North", "24 ms"]), INITIAL[1]];
const FILTER: Key = 1;
const DETAILS: Key = 89;
const CLOSE: Key = 90;
const REFRESH: Key = 91;

#[derive(Debug, Error)]
pub enum Failure {
    #[error(transparent)]
    Layout(#[from] panes::PaneError),
    #[error(transparent)]
    Control(#[from] ControlError),
    #[error("missing dashboard panel")]
    Missing,
}

pub struct Dashboard {
    table: Table<'static>,
    focus: Focus,
    nodes: Vec<Node<'static>>,
    pub view: Rect,
    pub scale: f32,
    pub query: String,
    updated: bool,
}
impl Dashboard {
    pub fn new() -> Result<Self, Failure> {
        let mut board = Self {
            table: Table::new(&INITIAL)?,
            focus: Focus::default(),
            nodes: Vec::new(),
            view: Rect::default(),
            scale: 1.,
            query: String::new(),
            updated: false,
        };
        board.resize(640., 240., 1.)?;
        board.send(Input::Focus(FILTER))?;
        Ok(board)
    }
    pub fn current(&self) -> Option<Key> {
        self.focus.current()
    }
    pub fn focused_label(&self) -> Option<&'static str> {
        self.label(self.current()?)
    }
    pub fn label(&self, key: Key) -> Option<&'static str> {
        self.nodes
            .iter()
            .find(|n| n.key == key)
            .map(|node| node.name)
            .or_else(|| {
                self.selected_station()
                    .filter(|row| row.key == key)
                    .map(|row| row.cells[0])
            })
    }
    pub fn nodes(&self) -> &[Node<'static>] {
        &self.nodes
    }
    pub fn rows(&self) -> &[Row<'static>] {
        self.table.rows()
    }
    pub fn active(&self) -> Option<Key> {
        self.focus.top().and(self.table.selected())
    }
    pub fn selected_station(&self) -> Option<Row<'static>> {
        self.table.selected_row()
    }
    pub fn metric(&self) -> Box<str> {
        let value = self
            .selected_station()
            .and_then(|row| row.cells[1].strip_suffix(" ms"))
            .and_then(|s| s.parse().ok());
        Metric {
            value,
            unit: "ms",
            change: None,
            age_seconds: None,
        }
        .format(0)
    }
    pub fn filter(&mut self, query: &str) -> Result<(), Failure> {
        self.query.clear();
        self.query.push_str(query);
        self.table.filter(query);
        self.layout()?;
        if self.active().is_none() {
            self.send(Input::Focus(FILTER))?;
        }
        Ok(())
    }
    pub fn update(&mut self) -> Result<(), Failure> {
        self.updated = !self.updated;
        self.table.refresh(match self.updated {
            true => &UPDATED,
            false => &INITIAL,
        })?;
        self.layout()
    }
    pub fn resize(&mut self, width: f32, height: f32, scale: f32) -> Result<(), Failure> {
        self.view = Rect {
            x: 0.,
            y: 0.,
            w: width,
            h: height,
        };
        self.scale = scale;
        self.layout()
    }
    pub fn dialog(&self) -> Rect {
        let size = (
            (360. * self.scale).min(self.view.w),
            (200. * self.scale).min(self.view.h),
        );
        place(
            self.view,
            ((self.view.w - size.0) / 2., (self.view.h - size.1) / 2.),
            size,
        )
    }
    fn layout(&mut self) -> Result<(), Failure> {
        let layout = Layout::col(
            std::iter::once("filter").chain(std::iter::repeat_n("row", self.rows().len().max(1))),
        )?;
        let frame = layout.resolve(self.view.w, self.view.h)?;
        let panel = |name: &str, index: usize| {
            frame
                .panels()
                .filter(|p| p.kind == name)
                .nth(index)
                .map(|p| *p.rect)
                .ok_or(Failure::Missing)
        };
        self.nodes.clear();
        self.nodes.push(Node::new(
            FILTER,
            panel("filter", 0)?,
            "Filter stations",
            Kind::TextBox,
        ));
        for (i, row) in self.table.rows().iter().enumerate() {
            self.nodes.push(
                Node::new(row.key, panel("row", i)?, row.cells[0], Kind::Row)
                    .with_value(row.cells[1])
                    .selected(self.table.selected() == Some(row.key)),
            );
        }
        let dialog = self.dialog();
        self.focus.reposition(DETAILS, dialog);
        let close = Rect {
            x: dialog.x + 12.,
            y: dialog.y + dialog.h * 0.36,
            w: (dialog.w - 24.).max(0.),
            h: dialog.h * 0.30,
        };
        let refresh = Rect {
            y: close.y + close.h,
            ..close
        };
        self.nodes
            .push(Node::new(CLOSE, close, "Close details", Kind::Button).inside(DETAILS));
        self.nodes
            .push(Node::new(REFRESH, refresh, "Update readings", Kind::Button).inside(DETAILS));
        Ok(())
    }
    pub fn send(&mut self, input: Input) -> Result<Option<Key>, Failure> {
        let change = self.focus.route(&self.nodes, input);
        match change.activated {
            Some(REFRESH) => self.update()?,
            Some(CLOSE) => {
                self.focus.dismiss(&self.nodes);
            }
            Some(key) if self.table.select(key) => {
                self.layout()?;
                self.focus
                    .open(Overlay::dialog(DETAILS, self.dialog()), &self.nodes)?;
            }
            _ => {}
        }
        Ok(change.activated)
    }
}
