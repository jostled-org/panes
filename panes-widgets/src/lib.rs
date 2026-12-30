#![doc = include_str!("../README.md")]

mod action;
mod badge;
mod checkbox;
mod choices;
mod collections;
mod composite;
pub use composite::{Composite, Motion};
mod date;
mod decimal;
mod details;
mod editor;
mod empty;
mod filter;
mod filter_editor;
mod fit;
mod fitting;
mod focus;
mod forms;
mod grid;
mod label;
mod log;
mod menu;
mod messages;
mod metric;
mod navigation;
mod node;
mod overlay;
mod pagination;
#[cfg(feature = "femtovg")]
mod paint;
mod parts;
mod progress;
mod scale;
mod selection;
#[cfg(feature = "femtovg")]
mod skin;
mod table;
#[cfg(feature = "femtovg")]
mod text;
mod timeline;
mod toasts;
mod toggle;
mod tooltip;
mod tree;
mod widget;
mod window;
pub use parts::{Mark, Part};
pub use widget::{Intent, Structure, Widget};

pub use action::{Action, Role};
pub use badge::{Badge, Tone};
pub use checkbox::Checkbox;
pub use choices::{ChoiceMode, Choices, Item};
pub use date::DateTimePicker;
pub use details::{Detail, key_values};
pub use editor::TextInput;
pub use empty::EmptyState;
pub use filter::{Field, FilterBuilder, Operator, Predicate, Value};
pub use filter_editor::FilterEditor;
pub use fit::Fit;
pub use fitting::fit_text_with;
pub use focus::{Change, Direction, Focus, Input};
pub use grid::Grid;
pub use label::{Alignment, Label, TextFlow};
pub use log::LogViewer;
pub use menu::ContextMenu;
pub use metric::Metric;
pub use navigation::Breadcrumbs;
pub use node::{ControlError, IconButton, Key, Kind, Node, Operation, State};
pub use overlay::{Overlay, place};
pub use pagination::Pagination;
#[cfg(feature = "femtovg")]
pub use paint::{RowImage, focus_frame, image, surface};
pub use progress::{Loading, Progress};
pub use scale::{NumericInput, Scale, Slider};
pub use selection::{Accordion, MultiSelect};
#[cfg(feature = "femtovg")]
pub use skin::Skin;
pub use table::{Order, Row, Table};
#[cfg(feature = "femtovg")]
pub use text::{Typeface, fit_text};
pub use timeline::{Event, Severity, Timeline};
pub use toasts::Toasts;
pub use toggle::Toggle;
pub use tooltip::Tooltip;
pub use tree::{Branch, Tree, TreeRow};
pub use window::window;

#[cfg(feature = "ratatui")]
mod terminal;
#[cfg(feature = "ratatui")]
pub use terminal::render_terminal;
#[cfg(feature = "ratatui")]
mod terminal_style;
#[cfg(feature = "ratatui")]
pub use terminal_style::TerminalStyle;
#[cfg(feature = "egui")]
mod immediate;
#[cfg(feature = "egui")]
pub use immediate::{EguiEvent, render_egui};
#[cfg(feature = "femtovg")]
mod canvas;
#[cfg(feature = "femtovg")]
mod canvas_style;
#[cfg(feature = "femtovg")]
pub use canvas::render_canvas;
#[cfg(feature = "femtovg")]
pub use canvas_style::{CanvasStyle, FocusStyle};
#[cfg(any(feature = "css", feature = "wasm"))]
mod html;
#[cfg(any(feature = "css", feature = "wasm"))]
pub use html::{WIDGET_CSS, WIDGET_JS};
#[cfg(feature = "css")]
mod css;
#[cfg(feature = "css")]
pub use css::render_css;
#[cfg(feature = "wasm")]
mod wasm;
#[cfg(feature = "wasm")]
pub use wasm::render_wasm;
mod grid_axis;
mod grid_frame;
mod grid_view;
mod virtual_grid;
pub use grid_frame::{GridFrame, GridLabel, GridLine, GridTile};
pub use grid_view::{GridHit, GridItem, GridView};
pub use virtual_grid::{CellKey, GridLayout, GridLoss, LostAxis, VirtualGrid, VirtualGridError};
mod grid_event;
pub use grid_event::{GridAction, GridEvent};
#[cfg(feature = "femtovg")]
mod grid_canvas;
mod grid_dom;
#[cfg(feature = "egui")]
mod grid_egui;
#[cfg(feature = "ratatui")]
mod grid_native;
pub use grid_dom::GRID_VIEWPORT_STYLE;
#[cfg(any(feature = "css", feature = "wasm"))]
mod grid_html;
