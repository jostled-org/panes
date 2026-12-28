use crate::{WIDGET_CSS, Widget, html::escape};
use panes::{Layout, PanelId};
use panes_css::PaneSelector;
use std::fmt::Write;

/// Matching stylesheet and DOM fragment in the layout's document order.
pub fn render_css<'a>(
    layout: &Layout,
    mut lookup: impl FnMut(PanelId) -> Option<&'a Widget>,
) -> (String, String) {
    let mut html = String::new();
    let mut parents = Vec::new();
    for (index, element) in panes_css::skeleton(layout).iter().enumerate() {
        while parents.last().copied() != element.parent {
            parents.pop();
            html.push_str("</div>");
        }
        let (name, value) = element.selector.attribute();
        write!(html, "<div {name}=\"{}\">", escape(&value)).ok();
        parents.push(index);
        if let PaneSelector::Panel { id, .. } = element.selector {
            append(&mut html, lookup(id));
        }
    }
    html.push_str(&"</div>".repeat(parents.len()));
    let mut css = panes_css::emit(layout);
    css.push_str(WIDGET_CSS);
    (css, html)
}
fn append(html: &mut String, view: Option<&Widget>) {
    if let Some(widget) = view {
        html.push_str(&widget.html());
    }
}
