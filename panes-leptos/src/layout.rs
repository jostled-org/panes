use leptos::{html, prelude::*};
use panes::{Layout, PanelId, Rect, ResolvedLayout};
use panes_css::{PaneElement, PaneSelector};
use std::sync::Arc;

/// Numeric scope keys are local to the document. A nested layout starts a new scope.
pub fn scoped_css(layout: &Layout, scope: u64) -> String {
    scope_rules(&panes_css::emit(layout), scope)
}

pub(crate) fn scope_rules(rules: &str, scope: u64) -> String {
    format!(
        "@scope ([data-panes=\"{scope}\"]) to ([data-panes]) {{ [data-pane-root] {{width:100%;height:100%}} [data-pane] {{min-width:0;min-height:0;overflow:hidden}} {rules} }}"
    )
}
pub fn panel_bounds(layout: &ResolvedLayout, id: PanelId, origin: (f32, f32)) -> Option<Rect> {
    let mut r = *layout.get(id)?;
    r.x += origin.0;
    r.y += origin.1;
    Some(r)
}
/// The browser owns flex/grid layout. Each child is constructed once.
#[component]
pub fn CssPanels<F, V>(layout: Layout, scope: u64, panel: F) -> impl IntoView
where
    F: Fn(PanelId) -> V + 'static,
    V: IntoView + 'static,
{
    let css = scoped_css(&layout, scope);
    let nodes = panes_css::skeleton(&layout);
    panel_tree(&nodes, css, scope, panel)
}

pub(crate) fn panel_tree<F, V>(
    nodes: &[PaneElement<'_>],
    css: String,
    scope: u64,
    panel: F,
) -> impl IntoView + use<F, V>
where
    F: Fn(PanelId) -> V + 'static,
    V: IntoView + 'static,
{
    let mut children: Vec<Vec<AnyView>> = (0..=nodes.len()).map(|_| Vec::new()).collect();
    for (index, node) in nodes.iter().enumerate().rev() {
        let (key, value) = node.selector.attribute();
        let content = match node.selector {
            PaneSelector::Panel { id, .. } => panel(id).into_any(),
            _ => std::mem::take(&mut children[index + 1])
                .into_iter()
                .rev()
                .collect_view()
                .into_any(),
        };
        let element = html::div()
            .attr(key, value.into_owned())
            .child(content)
            .into_any();
        let parent = match node.parent {
            Some(i) => i + 1,
            None => 0,
        };
        children[parent].push(element)
    }
    let root = std::mem::take(&mut children[0]);
    view! {<div data-panes=scope.to_string() style="width:100%;height:100%;overflow:hidden"><style>{css}</style>{root}</div>}
}
/// Panes owns geometry. The host supplies a new frame on resize.
#[component]
pub fn ResolvedPanels<F, V>(
    #[prop(into)] frame: Signal<Arc<ResolvedLayout>>,
    #[prop(optional, into)] origin: Signal<(f32, f32)>,
    panel: F,
) -> impl IntoView
where
    F: Fn(PanelId) -> V + Send + Clone + 'static,
    V: IntoView + 'static,
{
    let ids = move || frame.with(|layout| layout.panels().map(|p| p.id).collect::<Vec<_>>());
    view! {
    <div data-resolved="" style="position:relative;height:100%;width:100%;overflow:hidden">
    <For each=ids key=|id|*id children=move |id|{
    let style=move||frame.with(|layout|match panel_bounds(layout,id,origin.get()){
    Some(r) if r.w>0. && r.h>0.=>format!("position:absolute;overflow:hidden;left:{}px;top:{}px;width:{}px;height:{}px",r.x,r.y,r.w,r.h),
    _=>"display:none".to_owned()
    });
    view!{<div data-panel=id.raw().to_string() style=style>{panel(id)}</div>}
    }/>
    </div>}
}
