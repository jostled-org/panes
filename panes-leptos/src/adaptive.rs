use crate::layout::{panel_tree, scope_rules};
use leptos::prelude::*;
use panes::{Layout, PanelId};
use panes_css::{AdaptiveCssError, PaneElement, skeleton};
use thiserror::Error;

/// A breakpoint set that cannot share one mounted panel tree.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum AdaptivePanelError {
    #[error("adaptive panels require at least one layout")]
    Empty,
    #[error(transparent)]
    Breakpoint(#[from] AdaptiveCssError),
    #[error("breakpoint {index} changes the panel identities, order or nesting")]
    Incompatible { index: usize },
}

/// Emit scoped viewport queries for layouts with identical selectors and parent indices.
/// The first layout applies below the second width. Later widths are inclusive lower bounds.
pub fn scoped_adaptive_css(
    breakpoints: &[(u32, &Layout)],
    scope: u64,
) -> Result<String, AdaptivePanelError> {
    Ok(prepare(breakpoints, scope)?.css)
}

struct AdaptiveStyles<'a> {
    nodes: Box<[PaneElement<'a>]>,
    css: String,
}

fn prepare<'a>(
    breakpoints: &[(u32, &'a Layout)],
    scope: u64,
) -> Result<AdaptiveStyles<'a>, AdaptivePanelError> {
    let (_, first) = breakpoints.first().ok_or(AdaptivePanelError::Empty)?;
    let rules = panes_css::emit_adaptive(breakpoints)?;
    let nodes = skeleton(*first);
    for (index, (_, layout)) in breakpoints.iter().enumerate().skip(1) {
        let candidate = skeleton(*layout);
        let identity = |node: &PaneElement<'a>| (node.parent, node.selector);
        if !nodes
            .iter()
            .map(identity)
            .eq(candidate.iter().map(identity))
        {
            return Err(AdaptivePanelError::Incompatible { index });
        }
    }
    Ok(AdaptiveStyles {
        nodes,
        css: scope_rules(&rules, scope),
    })
}

/// Mount children once and let viewport media queries change the layout.
/// Invalid breakpoints reach the nearest Leptos ErrorBoundary before any panel is built.
#[component]
pub fn AdaptiveCssPanels<B, F, V>(breakpoints: B, scope: u64, panel: F) -> impl IntoView
where
    B: AsRef<[(u32, Layout)]>,
    F: Fn(PanelId) -> V + 'static,
    V: IntoView + 'static,
{
    let layouts: Box<[_]> = breakpoints
        .as_ref()
        .iter()
        .map(|(width, layout)| (*width, layout))
        .collect();
    prepare(&layouts, scope).map(|styles| panel_tree(&styles.nodes, styles.css, scope, panel))
}
