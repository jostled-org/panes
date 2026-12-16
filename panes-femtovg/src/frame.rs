use std::sync::Arc;

use panes::runtime::{Frame, LayoutRuntime};
use panes::{
    AdapterFrame, AnchorFailure, Layout, LayoutDiff, OverlayEntry, OverlayId, PaneError,
    PanelEntry, PanelId, Rect,
};

/// A resolved viewport in the caller's logical canvas units.
pub struct FemtoVgFrame<'a>(AdapterFrame<'a>);

impl FemtoVgFrame<'_> {
    /// Look up a visible panel by ID.
    pub fn get(&self, id: PanelId) -> Option<&Rect> {
        self.0.resolved().get(id)
    }

    /// Borrow panel geometry in the layout's kind-grouped order.
    pub fn panels(&self) -> impl Iterator<Item = PanelEntry<'_, &Rect>> {
        self.0.resolved().panels()
    }

    /// Borrow visible, anchored overlays in back-to-front order.
    pub fn overlays(&self) -> impl Iterator<Item = OverlayEntry<'_, &Rect>> {
        self.0.resolved().overlays()
    }

    /// Panel changes since the previous runtime resolve. Absent for stateless layouts.
    pub fn diff(&self) -> Option<LayoutDiff<'_>> {
        self.0.diff()
    }

    /// The underlying frame, available only for runtime resolves.
    pub fn inner(&self) -> Option<&Frame> {
        self.0.inner()
    }

    /// Overlays omitted because their anchors could not be resolved.
    pub fn overlay_failures(&self) -> &[(OverlayId, Arc<str>, AnchorFailure)] {
        self.0.overlay_failures()
    }
}

/// Resolve a runtime once, borrowing its diff until the frame is released.
pub fn resolve(
    runtime: &mut LayoutRuntime,
    width: f32,
    height: f32,
) -> Result<FemtoVgFrame<'_>, PaneError> {
    let frame = runtime.resolve(width, height)?;
    Ok(FemtoVgFrame(AdapterFrame::from_runtime(frame, runtime)))
}

/// Resolve an immutable layout without retaining a borrow of it.
pub fn resolve_layout(
    layout: &Layout,
    width: f32,
    height: f32,
) -> Result<FemtoVgFrame<'static>, PaneError> {
    let resolved = layout.resolve(width, height)?;
    Ok(FemtoVgFrame(AdapterFrame::from_stateless(resolved)))
}
