#![doc = include_str!("../README.md")]

#[cfg(feature = "femtovg")]
mod canvas;
mod cartesian;
mod data;
mod decorations;
mod error;
mod history;
#[cfg(feature = "egui")]
mod immediate;
mod interaction;
mod labels;
mod layout;
mod model;
mod scene;
mod special;
#[cfg(any(feature = "css", feature = "wasm"))]
mod svg;
#[cfg(feature = "ratatui")]
mod terminal;
#[cfg(feature = "widgets")]
mod widgets;

pub use error::ChartError;
pub use history::History;
pub use interaction::{Command, Domain, Handle, Input, Inspection, Item, Mode, Window};
pub use labels::{DefaultLabels, Labels};
pub use model::{
    Annotation, Axis, Chart, Color, Event, Kind, Limit, Link, Node, Orientation, Sample, Series,
    Stack, Theme, Threshold, Value,
};
#[cfg(feature = "css")]
pub use panes_css::render_html as render_css;
#[cfg(feature = "wasm")]
pub use panes_wasm::render_html as render_wasm;
pub use scene::{Legend, Mark, Point, Scene, Shape, Target, Tick, Zone};
