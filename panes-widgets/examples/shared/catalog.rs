//! Executable control samples shared between the terminal and browser galleries.
use panes::Rect;
use panes_widgets::*;
use time::{Duration, OffsetDateTime};

const AREA: Rect = Rect {
    x: 0.,
    y: 0.,
    w: 200.,
    h: 140.,
};
const ITEMS: [Item; 3] = [
    Item::new(1, "Stations"),
    Item::new(2, "North"),
    Item::new(3, "Sensors"),
];
const ROWS: [Row; 3] = [
    Row::new(1, &["North", "18"]),
    Row::new(2, &["East", "45"]),
    Row::new(3, &["South", "36"]),
];
const BRANCHES: [Branch; 3] = [
    Branch::new(1, None, &["Stations", ""]),
    Branch::new(2, Some(1), &["North", "18"]),
    Branch::new(3, Some(1), &["East", "45"]),
];

pub struct Sample {
    pub name: &'static str,
    pub value: Box<str>,
}
struct Gallery {
    next: bool,
    entries: Vec<Sample>,
}
impl Gallery {
    fn add(&mut self, name: &'static str, value: impl Into<Box<str>>) {
        self.entries.push(Sample {
            name,
            value: value.into(),
        });
    }
    fn either<T>(&self, first: T, second: T) -> T {
        match self.next {
            true => second,
            false => first,
        }
    }
    fn choice(&mut self, name: &'static str, mode: ChoiceMode) -> Result<(), ControlError> {
        let mut list = Choices::new(mode, &ITEMS, Some(1))?;
        list.open();
        if self.next {
            list.step(Direction::Down);
        }
        list.commit();
        self.add(name, list.display());
        Ok(())
    }
    fn controls(&mut self) -> Result<(), ControlError> {
        let text = Label::new("North station", Alignment::Start);
        let lines = text.lines(self.either(8., 20.), TextFlow::Truncate, measure)?;
        self.add("Label", lines.join(" "));
        let button = Node::new(1, AREA, "Refresh", Kind::Button);
        let event = self.either(Input::Focus(1), Input::Pointer(10., 10.));
        let change = Focus::default().route(&[button], event);
        self.add(
            "Button",
            match change.activated {
                Some(_) => "Refreshed",
                None => button.name,
            },
        );
        let icon = IconButton::new(1, AREA, self.either("Play", "Pause"), self.either("▶", "Ⅱ"))?;
        self.add(
            "Icon button",
            format!("{}  {}", icon.icon, icon.button.name),
        );
        let mut edit = TextInput::single("North");
        if self.next {
            edit.replace_selection(" station")?;
        }
        self.add("Text input", edit.commit(|s| !s.is_empty())?);
        let mut check = Checkbox::Mixed;
        if self.next {
            check.toggle();
        }
        self.add("Checkbox", check.value());
        let mut switch = Toggle::default();
        switch.apply(1, change);
        self.add(
            "Toggle switch",
            match switch.on() {
                true => "Sound on",
                false => "Sound off",
            },
        );
        self.choice("Dropdown", ChoiceMode::Select)?;
        let mut tip = Tooltip::default();
        tip.update(false, self.next);
        self.add(
            "Tooltip",
            match tip.place(AREA, AREA, (90., 24.)) {
                Some(_) => "Refresh readings",
                None => "Hidden",
            },
        );
        Ok(())
    }
    fn navigation(&mut self) -> Result<(), ControlError> {
        self.choice("Sidebar", ChoiceMode::Sidebar)?;
        self.choice("Tabs", ChoiceMode::Tabs)?;
        let opener = Node::new(1, AREA, "Details", Kind::Button);
        let close = Node::new(2, AREA, "Close", Kind::Button).inside(7);
        let mut focus = Focus::default();
        focus.route(&[opener], Input::Focus(1));
        focus.open(Overlay::dialog(7, AREA), &[close])?;
        if self.next {
            focus.dismiss(&[opener]);
        }
        self.add(
            "Modal dialog",
            match focus.current() {
                Some(2) => "Close focused",
                _ => "Details focused",
            },
        );
        let mut queue = Toasts::default();
        queue.push(1, "Saved");
        queue.push(2, "All changes synced");
        if self.next {
            queue.dismiss(1);
        }
        self.add("Toast", queue.announce().ok_or(ControlError::InvalidValue)?);
        let badge = self.either(
            Badge {
                tone: Tone::Warning,
                text: "Delayed",
            },
            Badge {
                tone: Tone::Success,
                text: "Online",
            },
        );
        self.add("Status badge", badge.node(1, AREA).name);
        let loading = Loading::new(self.next);
        self.add(
            "Loading indicator",
            format!("Busy · phase {:.1}", loading.phase(500)),
        );
        let empty = self.either(EmptyState::no_data(None), EmptyState::no_matches(Some(1)));
        self.add("Empty state", empty.message);
        Ok(())
    }
    fn data(&mut self) -> Result<(), ControlError> {
        let mut table = Table::new(&ROWS)?;
        table.sort(1, self.either(Order::Ascending, Order::Descending))?;
        self.add(
            "Sortable data table",
            table
                .rows()
                .iter()
                .map(|row| row.cells[0])
                .collect::<Vec<_>>()
                .join(" · "),
        );
        let mut tree = Tree::new(&BRANCHES)?;
        if self.next {
            tree.toggle(1);
        }
        self.add(
            "Tree view",
            tree.visible()
                .iter()
                .map(|r| r.row.cells[0])
                .collect::<Vec<_>>()
                .join(" › "),
        );
        let details = key_values(
            &[("Region", self.either(None, Some("North")))],
            30.,
            measure,
        )?;
        self.add(
            "Key-value list",
            format!("{}  {}", details[0].label, details[0].value),
        );
        let progress = Progress::determinate(self.either(1, 3), 4)?;
        self.add(
            "Progress bar",
            progress.value().ok_or(ControlError::InvalidValue)?,
        );
        let metric = Metric {
            value: self.either(None, Some(0.)),
            unit: "ms",
            age_seconds: Some(2),
            change: Some(-3.),
        };
        self.add("Metric display", metric.format(0));
        Ok(())
    }
    fn forms(&mut self) -> Result<(), ControlError> {
        self.choice("Radio group", ChoiceMode::Radio)?;
        let scale = Scale::new(0, 100, 5)?;
        let mut numeric = NumericInput::new(scale, 1, 0)?;
        numeric.edit(self.either("1.5", "2.0"));
        numeric.commit()?;
        self.add("Numeric input", numeric.draft());
        let password = TextInput::password(self.either("sample", "sample edit"));
        self.add("Password input", password.display().as_ref());
        let mut combo = Choices::new(ChoiceMode::ComboBox, &ITEMS, None)?;
        combo.search(self.either("nor", "sen"));
        combo.commit();
        self.add("Searchable combobox", combo.display());
        let mut multi = MultiSelect::default();
        multi.add(1);
        if self.next {
            multi.add(2);
        }
        self.add("Multi-select", format!("{} selected", multi.keys().count()));
        let start = OffsetDateTime::UNIX_EPOCH;
        let mut picker = DateTimePicker::new(start, start + Duration::days(1), start)?;
        if self.next {
            picker.advance(Duration::hours(6))?;
        }
        self.add(
            "Date/time picker",
            format!("{:02}:00 UTC", picker.value().hour()),
        );
        let mut slider = Slider::new(scale, 0)?;
        slider.drag(AREA, self.either(50., 150.));
        self.add("Slider", format!("{}%", slider.value()));
        let area = TextInput::multiline("North relay\nSouth relay");
        self.add(
            "Text area",
            area.visible_lines(16., 1, usize::from(self.next), measure)?
                .join(" "),
        );
        Ok(())
    }
    fn extended(&mut self) -> Result<(), ControlError> {
        let crumbs = Breadcrumbs::new(&ITEMS)?;
        let (hidden, shown) = crumbs.layout(self.either(80., 9.), |s| s.len() as f32 + 1.);
        let prefix = match hidden.is_empty() {
            true => "",
            false => "… › ",
        };
        self.add(
            "Breadcrumbs",
            format!(
                "{prefix}{}",
                shown.iter().map(|i| i.name).collect::<Vec<_>>().join(" › ")
            ),
        );
        let mut focus = Focus::default();
        let opener = Node::new(20, AREA, "Browse", Kind::Button);
        let mut menu = ContextMenu::open(11, AREA, opener, None, &ITEMS, &mut focus)?;
        if self.next {
            menu.route(&mut focus, Input::Next, &[opener]);
        }
        let item = menu
            .entries()
            .iter()
            .find(|n| Some(n.key) == focus.current())
            .ok_or(ControlError::NoFocusTarget)?;
        self.add("Context menu", item.name);
        let mut sections = Accordion::new(false);
        if self.next {
            sections.toggle(1);
        }
        self.add(
            "Accordion",
            match sections.expanded(1) {
                true => "− Network · 18 ms",
                false => "+ Network",
            },
        );
        let mut commands = Choices::new(ChoiceMode::Commands, &ITEMS, None)?;
        commands.search(self.either("st", "no"));
        let key = commands.commit().ok_or(ControlError::InvalidValue)?;
        self.add("Command palette", format!("Run command {key}"));
        let drawer = Overlay::drawer(1, AREA, self.either(80., 220.), self.next);
        self.add(
            "Drawer",
            format!("{:.0} px · modal {}", drawer.bounds.w, drawer.modal),
        );
        Ok(())
    }
    fn advanced(&mut self) -> Result<(), ControlError> {
        let mut grid = Grid::new(&ROWS, &[120., 80.])?;
        grid.scroll(usize::from(self.next), 48., 24.);
        self.add(
            "Virtualized grid",
            grid.window()
                .iter()
                .map(|r| r.cells[0])
                .collect::<Vec<_>>()
                .join(" · "),
        );
        let mut tree = Tree::new(&BRANCHES)?;
        tree.toggle(1);
        tree.sort(1, self.either(Order::Ascending, Order::Descending))?;
        self.add("Tree grid", tree.visible()[1].row.cells.join(" · "));
        let mut log = LogViewer::new(2)?;
        log.push("Connected");
        if self.next {
            log.push("Reading 24 ms");
        }
        self.add(
            "Log viewer",
            log.window(1).next().ok_or(ControlError::InvalidValue)?.1,
        );
        let mut timeline = Timeline::default();
        timeline.insert(Event {
            key: 1,
            timestamp: 10,
            category: "Disk",
            severity: Severity::Info,
            details: "Disk ready",
        });
        timeline.insert(Event {
            key: 2,
            timestamp: 30,
            category: "Link",
            severity: Severity::Warning,
            details: "Link slow",
        });
        let entry = timeline
            .events(None, self.either(None, Some(Severity::Warning)))
            .next()
            .ok_or(ControlError::InvalidValue)?;
        self.add("Event timeline", entry.details);
        let mut pages = Pagination::new(35, 10)?;
        if self.next {
            pages.advance();
        }
        self.add(
            "Pagination",
            format!("Page {} of {}", pages.index() + 1, pages.pages()),
        );
        let mut filter = FilterBuilder::default();
        filter.add(
            1,
            Field::Number(1),
            Operator::Greater,
            self.either("20", "40"),
        )?;
        let count = ROWS.iter().filter(|&&row| filter.matches(row)).count();
        self.add("Filter builder", format!("Matches · {count}"));
        Ok(())
    }
}

fn measure(text: &str) -> Result<f32, ControlError> {
    Ok(text.chars().count() as f32)
}
pub fn samples(next: bool) -> Result<Vec<Sample>, ControlError> {
    let mut gallery = Gallery {
        next,
        entries: Vec::new(),
    };
    gallery.controls()?;
    gallery.navigation()?;
    gallery.data()?;
    gallery.forms()?;
    gallery.extended()?;
    gallery.advanced()?;
    Ok(gallery.entries)
}
