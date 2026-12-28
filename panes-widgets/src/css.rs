use crate::{WIDGET_CSS, Widget};
use panes::{Layout, PanelId};

/// Matching stylesheet and DOM fragment in the layout's document order.
pub fn render_css<'a>(
    layout: &Layout,
    mut lookup: impl FnMut(PanelId) -> Option<&'a Widget>,
) -> (String, String) {
    let html = panes_css::render_html(layout, |id| lookup(id).map(Widget::html));
    let mut css = panes_css::emit(layout);
    css.push_str(WIDGET_CSS);
    (css, html)
}
