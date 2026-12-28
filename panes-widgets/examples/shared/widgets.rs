//! A single application model for every renderer.
use panes::Rect;
use panes_widgets::*;
use time::{Duration, OffsetDateTime};
const ITEMS: [Item; 3] = [
    Item::new(1, "North"),
    Item::new(2, "East"),
    Item::new(3, "West"),
];
const ROWS: [Row; 3] = [
    Row::new(1, &["North", "18"]),
    Row::new(2, &["East", "32"]),
    Row::new(3, &["West", "27"]),
];
const BRANCHES: [Branch; 3] = [
    Branch::new(8, None, &["Stations", ""]),
    Branch::new(1, Some(8), &["North", "18"]),
    Branch::new(2, Some(8), &["East", "32"]),
];

pub fn gallery() -> Result<Vec<Widget>, ControlError> {
    Showcase::new()?.views()
}

pub struct Showcase {
    alerts: Checkbox,
    sound: Toggle,
    volume: Slider,
    choices: Vec<(Key, Choices<'static>)>,
    tree: Tree<'static>,
    branches: Tree<'static>,
    table: Table<'static>,
    grid: Grid<'static>,
    multi: MultiSelect,
    accordion: Accordion,
    log: LogViewer,
    pages: Pagination,
    filters: FilterBuilder,
    text: TextInput,
    notes: TextInput,
    number: NumericInput,
    date: DateTimePicker,
}

impl Showcase {
    pub fn new() -> Result<Self, ControlError> {
        let mut grid = Grid::new(&ROWS, &[160., 80.])?;
        grid.scroll(0, 72., 24.);
        let mut branches = Tree::new(&BRANCHES)?;
        branches.toggle(8);
        let mut tree = Tree::new(&[
            Branch::new(8, None, &["Stations"]),
            Branch::new(1, Some(8), &["North"]),
            Branch::new(2, Some(8), &["East"]),
        ])?;
        tree.toggle(8);
        let mut log = LogViewer::new(128)?;
        log.push("Connected to North");
        log.push("Reading received");
        let mut filters = FilterBuilder::default();
        filters.add(1, Field::Number(1), Operator::Less, "30")?;
        let mut multi = MultiSelect::default();
        multi.add(1);
        let epoch = OffsetDateTime::UNIX_EPOCH;
        Ok(Self {
            alerts: Checkbox::Checked,
            sound: Toggle(true),
            volume: Slider::new(Scale::new(0, 100, 5)?, 65)?,
            choices: lists()?,
            tree,
            branches,
            grid,
            table: Table::new(&ROWS)?,
            multi,
            accordion: Accordion::new(false),
            log,
            pages: Pagination::new(40, 10)?,
            filters,
            text: TextInput::single("North"),
            notes: TextInput::multiline("Station notes\nRelay online"),
            number: NumericInput::new(Scale::new(0, 100, 5)?, 0, 20)?,
            date: DateTimePicker::new(epoch, epoch + Duration::days(36500), epoch)?,
        })
    }

    fn list(&self, key: Key, name: &str) -> Result<Widget, ControlError> {
        let (_, choices) = self
            .choices
            .iter()
            .find(|(id, _)| *id == key)
            .ok_or(ControlError::InvalidValue)?;
        Ok(Widget::choices(key, name, choices))
    }
    pub fn views(&self) -> Result<Vec<Widget>, ControlError> {
        let mut toasts = Toasts::default();
        toasts.push(12, "Changes saved");
        let icon = IconButton::new(3, Rect::default(), "Add station", "+")?;
        let mut views = vec![
            Widget::label(1, Label::new("Network overview", Alignment::Start)),
            Widget::button(2, "Refresh readings"),
            Widget::icon_button(&icon),
            Widget::editor(4, "Station", &self.text),
            Widget::checkbox(5, "Alerts", self.alerts),
            Widget::toggle(6, "Sound", &self.sound),
            self.list(7, "Station")?,
            Widget::tooltip(8, "Refresh the selected station"),
            self.list(9, "Destinations")?,
            self.list(10, "Locations")?,
            Widget::dialog(11, "Station details", "North is online"),
            Widget::toast(&toasts).ok_or(ControlError::InvalidValue)?,
            Widget::badge(
                13,
                &Badge {
                    tone: Tone::Success,
                    text: "Online",
                },
            ),
            Widget::loading(14, "Connecting", &Loading::new(false), 400),
            Widget::empty(15, &EmptyState::no_matches(Some(1)), "Clear filter"),
            Widget::table(16, "Stations", &["Station", "ms"], &self.table),
            Widget::tree(17, "Locations", &self.tree),
            Widget::details(
                18,
                "Properties",
                &[("Station", Some("North")), ("Region", None)],
            ),
            Widget::progress(19, "Sync", Progress::determinate(3, 4)?),
            Widget::metric(
                20,
                "Latency",
                &Metric {
                    value: Some(18.),
                    unit: "ms",
                    change: Some(-2.),
                    age_seconds: Some(5),
                },
                0,
            ),
        ];
        views.extend(self.additional()?);
        Ok(views)
    }
    fn additional(&self) -> Result<Vec<Widget>, ControlError> {
        let mut timeline = Timeline::default();
        timeline.insert(Event {
            key: 1,
            timestamp: 10,
            category: "Link",
            severity: Severity::Info,
            details: "Online",
        });
        timeline.insert(Event {
            key: 2,
            timestamp: 20,
            category: "CPU",
            severity: Severity::Warning,
            details: "Busy",
        });
        let area = Rect {
            x: 0.,
            y: 0.,
            w: 260.,
            h: 140.,
        };
        let menu = ContextMenu::open(
            30,
            area,
            Node::new(1, area, "Select", Kind::Button),
            None,
            &ITEMS,
            &mut Focus::default(),
        )?;
        Ok(vec![
            self.list(21, "Region")?,
            Widget::number(22, "Threshold", &self.number),
            Widget::editor(23, "Password", &TextInput::password("hidden-value")),
            self.list(24, "Search stations")?,
            Widget::multi_select(25, "Compare", &ITEMS, &self.multi),
            Widget::date_time(26, "Recorded", &self.date)?,
            Widget::slider(27, "Volume", &self.volume),
            Widget::editor(28, "Notes", &self.notes),
            Widget::breadcrumbs(
                29,
                "Path",
                &Breadcrumbs::new(&[Item::new(1, "Home"), Item::new(2, "Sites"), ITEMS[2]])?,
            ),
            Widget::menu(30, "Open station", &menu),
            Widget::accordion(
                31,
                "Readings",
                &[(ITEMS[0], "18 ms"), (ITEMS[1], "32 ms")],
                &self.accordion,
            ),
            self.list(32, "Jump to station")?,
            Widget::drawer(33, "Stations", &ITEMS),
            Widget::grid(34, "Live data", &self.grid),
            Widget::tree(35, "Station grid", &self.branches),
            Widget::log(36, "Activity", &self.log, 2),
            Widget::timeline(37, "History", timeline.events(None, None)),
            Widget::pagination(38, "Results", &self.pages),
            Widget::filter_builder(39, "Filters", &["Station", "Latency"], &self.filters),
        ])
    }
}

fn lists() -> Result<Vec<(Key, Choices<'static>)>, ControlError> {
    use ChoiceMode::{ComboBox, Commands, Radio, Select, Sidebar, Tabs};
    [
        (7, Select),
        (9, Sidebar),
        (10, Tabs),
        (21, Radio),
        (24, ComboBox),
        (32, Commands),
    ]
    .into_iter()
    .map(|(key, mode)| {
        let mut choices = Choices::new(mode, &ITEMS, Some(1))?;
        if mode == Commands {
            choices.open();
        }
        Ok((key, choices))
    })
    .collect()
}

impl Showcase {
    pub fn apply(&mut self, key: Key, intent: Intent, text: &str) -> Result<(), ControlError> {
        if let Some((_, list)) = self.choices.iter_mut().find(|(id, _)| *id == key) {
            return apply_list(list, intent, text);
        }
        match (key, intent) {
            (4, Intent::Edit) => self.text = TextInput::single(text),
            (5, Intent::Toggle) => {
                self.alerts.toggle();
            }
            (6, Intent::Toggle) => self.sound.0 = !self.sound.on(),
            (16, Intent::Sort(index)) => self.sort(index)?,
            (16, Intent::Choose(id)) => {
                self.table.select(id);
            }
            (17, Intent::Expand(id)) => {
                self.tree.toggle(id);
            }
            (17, Intent::Choose(id)) => {
                self.tree.select(id);
            }
            (22, Intent::Edit) => self.number.edit(text),
            (25, Intent::Choose(id)) => self.toggle_item(id),
            (26, Intent::Edit) => self.date.type_value(text)?,
            (27, Intent::Set(value)) => {
                self.volume.set(value)?;
            }
            (28, Intent::Edit) => self.notes = TextInput::multiline(text),
            (31, Intent::Expand(id)) => {
                self.accordion.toggle(id);
            }
            (34, Intent::Choose(id)) => {
                self.grid.select(id);
            }
            (35, Intent::Expand(id)) => {
                self.branches.toggle(id);
            }
            (35, Intent::Choose(id)) => {
                self.branches.select(id);
            }
            (36, Intent::Choose(id)) => {
                self.log.select(id);
            }
            (36, Intent::Follow(true)) => self.log.resume(),
            (36, Intent::Follow(false)) => self.log.pause(0),
            (38, Intent::Page(page)) => {
                self.pages.go_to(page);
            }
            (39, Intent::Remove(id)) => self.filters.remove(id),
            (39, Intent::Add) => self.add_clause()?,
            (_, Intent::Activate | Intent::Choose(_) | Intent::Dismiss) => {}
            _ => return Err(ControlError::InvalidValue),
        }
        Ok(())
    }
    fn toggle_item(&mut self, id: Key) {
        if !self.multi.remove(id) {
            self.multi.add(id);
        }
    }
    fn sort(&mut self, index: usize) -> Result<(), ControlError> {
        let order = match self.table.ordering() {
            Some((current, Order::Ascending)) if current == index => Order::Descending,
            _ => Order::Ascending,
        };
        self.table.sort(index, order)
    }
    fn add_clause(&mut self) -> Result<(), ControlError> {
        let key = match self.filters.clauses().last() {
            Some(last) => last.key + 1,
            None => 1,
        };
        self.filters
            .add(key, Field::Number(1), Operator::Greater, "15")
    }
}
fn apply_list(list: &mut Choices<'_>, intent: Intent, text: &str) -> Result<(), ControlError> {
    match intent {
        Intent::Edit => list.search(text),
        Intent::Open if list.is_open() => list.cancel(),
        Intent::Open => list.open(),
        Intent::Choose(id) => {
            list.choose(id).ok_or(ControlError::InvalidValue)?;
        }
        _ => return Err(ControlError::InvalidValue),
    }
    Ok(())
}
