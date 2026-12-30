#![doc = include_str!("../README.md")]
mod adaptive;
pub use adaptive::{AdaptiveCssPanels, AdaptivePanelError, scoped_adaptive_css};
mod layout;
mod viewport;
pub use layout::{CssPanels, ResolvedPanels, panel_bounds, scoped_css};
pub use viewport::{Measure, Viewport};
#[cfg(feature = "widgets")]
mod identity;
#[cfg(feature = "widgets")]
pub use identity::{ControlEvent, RowKey, control_event, row_keys};
#[cfg(feature = "widgets")]
mod controls;
#[cfg(feature = "widgets")]
mod fields;
#[cfg(feature = "widgets")]
mod grid;
#[cfg(feature = "widgets")]
mod hierarchy;
#[cfg(feature = "widgets")]
mod keyboard;
#[cfg(feature = "widgets")]
mod options;
#[cfg(feature = "widgets")]
mod semantics;
#[cfg(feature = "widgets")]
pub use controls::{Control, Modal};
pub const STYLES: &str = include_str!("panes.css");
#[cfg(feature = "charts")]
mod canvas;
#[cfg(feature = "charts")]
mod charts;
#[cfg(feature = "charts")]
mod vector;
#[cfg(feature = "charts")]
pub use charts::{ChartEvent, ChartView, Surface, theme_style};
#[cfg(feature = "widgets")]
mod virtual_grid;
#[cfg(feature = "widgets")]
pub use virtual_grid::VirtualGridView;
