use leptos::{html, prelude::*};
use wasm_bindgen::{JsCast, closure::Closure};
use web_sys::{HtmlDivElement, ResizeObserver};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Viewport {
    pub width: f32,
    pub height: f32,
    pub density: f64,
}
impl Viewport {
    fn read(node: &HtmlDivElement) -> Self {
        let size = node.get_bounding_client_rect();
        Self {
            width: size.width() as f32,
            height: size.height() as f32,
            density: window().device_pixel_ratio(),
        }
    }
}
/// Observe the allocated box. Children cannot feed their intrinsic size back into it.
#[component]
pub fn Measure(on_resize: Callback<Viewport>, children: Children) -> impl IntoView {
    let element = NodeRef::<html::Div>::new();
    let last = StoredValue::new(None);
    let density = RwSignal::new(window().device_pixel_ratio());
    Effect::new(move |_| {
        let node = element.get()?;
        let ratio = density.get();
        let notify = move || {
            let next = Viewport::read(&node);
            if next.density != ratio {
                density.set(next.density);
            }
            if last.get_value() != Some(next) {
                last.set_value(Some(next));
                on_resize.run(next)
            }
        };
        notify();
        let listener = Closure::<dyn FnMut()>::new(notify);
        let callback = listener.as_ref().unchecked_ref();
        let observer = ResizeObserver::new(callback).ok()?;
        let media = window()
            .match_media(&format!("(resolution: {ratio}dppx)"))
            .ok()
            .flatten();
        if let Some(query) = &media {
            let _ = query.add_event_listener_with_callback("change", callback);
        }
        observer.observe(element.get_untracked()?.as_ref());
        window()
            .add_event_listener_with_callback("resize", callback)
            .ok();
        let cleanup = StoredValue::new_local((listener, observer, media));
        on_cleanup(move || {
            cleanup.with_value(|(listener, observer, media)| {
                observer.disconnect();
                if let Some(query) = media {
                    let _ = query.remove_event_listener_with_callback(
                        "change",
                        listener.as_ref().unchecked_ref(),
                    );
                }
                let _ = window().remove_event_listener_with_callback(
                    "resize",
                    listener.as_ref().unchecked_ref(),
                );
            });
        });
        Some(())
    });
    view! {<div node_ref=element data-measure="" style="width:100%;height:100%;contain:size;overflow:hidden">{children()}</div>}
}
