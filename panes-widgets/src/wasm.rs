use crate::Widget;
use panes::{PanelId, ResolvedLayout};
use std::fmt::Write;

/// Position accessible DOM controls at the same f64 coordinates as the WASM panel buffer.
/// Place the result in a positioned container with the resolved layout's dimensions.
pub fn render_wasm<'a>(
    layout: &ResolvedLayout,
    mut lookup: impl FnMut(PanelId) -> Option<&'a Widget>,
) -> String {
    let mut html = String::new();
    for panel in panes_wasm::panels(layout) {
        if let Some(view) = lookup(panel.id) {
            let r = panel.rect;
            write!(html,"<div data-panel=\"{}\" style=\"position:absolute;left:{}px;top:{}px;width:{}px;height:{}px;overflow:auto\">{}</div>",panel.id.raw(),r.x,r.y,r.w,r.h,view.html()).ok();
        }
    }
    html
}
