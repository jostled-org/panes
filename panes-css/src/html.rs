pub(crate) fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}
use crate::PaneSelector;
use panes::{Layout, PanelId};
use std::fmt::Write;

/// Render the layout skeleton once. The callback returns trusted HTML for each panel.
/// Pair the result with the stylesheet from [`crate::emit`].
pub fn render_html(layout: &Layout, mut lookup: impl FnMut(PanelId) -> Option<String>) -> String {
    let mut html = String::new();
    let mut parents = Vec::new();
    for (index, element) in crate::skeleton(layout).iter().enumerate() {
        while parents.last().copied() != element.parent {
            parents.pop();
            html.push_str("</div>");
        }
        let (name, value) = element.selector.attribute();
        write!(html, "<div {name}=\"{}\">", escape(&value)).ok();
        parents.push(index);
        if let PaneSelector::Panel { id, .. } = element.selector {
            html.extend(lookup(id));
        }
    }
    html.push_str(&"</div>".repeat(parents.len()));
    html
}
