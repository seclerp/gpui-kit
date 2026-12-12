use std::cell::Cell;

use gpui::{
    AnyElement, App, Bounds, Element, ElementId, GlobalElementId, InspectorElementId, IntoElement,
    LayoutId, Pixels, Window,
};

thread_local! {
    /// How many drag area scopes are laying out, innermost or not.
    static DRAG_AREA_DEPTH: Cell<usize> = const { Cell::new(0) };
}

/// Whether the element being laid out sits inside a [`drag_area_scope`].
pub(crate) fn is_active() -> bool {
    DRAG_AREA_DEPTH.with(|depth| depth.get() > 0)
}

/// Marks `child` as a native window drag area, such as a title bar.
///
/// On Windows the drag area is reported to the OS as the caption. A press on a
/// control inside it then starts the native move loop, which swallows the
/// release, so the control never receives its click. Buttons laid out inside
/// the scope occlude their hitbox, so the press stays an in-window click.
/// Non-interactive content keeps the drag area and still moves the window.
pub fn drag_area_scope(child: impl IntoElement) -> DragAreaScope {
    DragAreaScope {
        inner: child.into_any_element(),
    }
}

/// The element returned by [`drag_area_scope`].
pub struct DragAreaScope {
    inner: AnyElement,
}

impl Element for DragAreaScope {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        DRAG_AREA_DEPTH.with(|depth| depth.set(depth.get() + 1));
        let layout_id = self.inner.request_layout(window, cx);
        DRAG_AREA_DEPTH.with(|depth| depth.set(depth.get() - 1));
        (layout_id, ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.inner.prepaint(window, cx);
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.inner.paint(window, cx);
    }
}
