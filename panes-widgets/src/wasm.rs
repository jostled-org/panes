use crate::Widget;
use panes::{PanelId, ResolvedLayout};

/// Position accessible DOM controls at the same f64 coordinates as the WASM panel buffer.
/// Place the result in a positioned container with the resolved layout's dimensions.
pub fn render_wasm<'a>(
    layout: &ResolvedLayout,
    mut lookup: impl FnMut(PanelId) -> Option<&'a Widget>,
) -> String {
    panes_wasm::render_html(layout, |id| lookup(id).map(Widget::html))
}
