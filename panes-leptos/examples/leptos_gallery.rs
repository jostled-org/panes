#![cfg(target_arch = "wasm32")]
use leptos::{mount::mount_to_body, prelude::*};
use panes::{Layout, fixed, grow};
use panes_leptos::{AdaptiveCssPanels, CssPanels, Measure, ResolvedPanels, STYLES, Viewport};
use std::sync::Arc;
use wasm_bindgen::prelude::*;
#[cfg(feature = "widgets")]
#[path = "gallery/controls.rs"]
mod controls;
#[cfg(feature = "widgets")]
#[path = "gallery/fixtures.rs"]
pub mod fixtures;
#[cfg(feature = "widgets")]
#[path = "gallery/matrix.rs"]
mod matrix;
#[cfg(feature = "charts")]
#[path = "gallery/plots.rs"]
mod plots;
#[cfg(feature = "charts")]
#[path = "gallery/stream.rs"]
mod stream;
#[cfg(feature = "charts")]
#[path = "gallery/telemetry.rs"]
pub mod telemetry;

#[wasm_bindgen(start)]
pub fn start() {
    mount_to_body(|| view! {<Gallery/>});
}

#[component]
fn Gallery() -> impl IntoView {
    let light = RwSignal::new(false);
    let mounted = RwSignal::new(true);
    let ticks = RwSignal::new(0_u32);
    let error = RwSignal::new(String::new());
    let demo = move || {
        let layout = layouts(error);
        #[cfg(feature = "widgets")]
        let controls = (controls::gallery(ticks, error), matrix::gallery(error));
        #[cfg(not(feature = "widgets"))]
        let controls = ();
        #[cfg(feature = "charts")]
        let plots = plots::gallery(light, ticks, error);
        #[cfg(not(feature = "charts"))]
        let plots = ();
        view! {<section id="mounted">{layout}{controls}{plots}</section>}
    };
    view! {
    <style>{STYLES}</style>
    <main style=move||theme(light.get())>
    <header><h1>"Panes / Leptos"</h1><button id="theme" on:click=move|_|light.update(|x|*x = !*x)>"Theme"</button>
    <button id="mount" on:click=move|_|mounted.update(|x|*x = !*x)>"Toggle panels"</button>
    <output id="ticks">{move||ticks.get()}</output></header>
    <div id="error" role="alert">{move||error.get()}</div>
    <Show when=move||mounted.get()>{demo}</Show>
    </main>}
}
#[cfg(feature = "charts")]
fn theme(light: bool) -> String {
    panes_leptos::theme_style(match light {
        true => panes_charts::Theme::light(),
        false => panes_charts::Theme::dark(),
    })
}
#[cfg(not(feature = "charts"))]
fn theme(light: bool) -> String {
    match light{
 true=>"--pl-bg:#f7faf9;--pl-ink:#182737;--pl-grid:#c6d6de;--pl-accent:#0a4e41;--pl-alert:#973317",
 false=>"--pl-bg:#09131e;--pl-ink:#eff4fa;--pl-grid:#364a5e;--pl-accent:#9ff6ce;--pl-alert:#ffab82"
 }.to_owned()
}
fn layouts(error: RwSignal<String>) -> AnyView {
    match make_layouts(error) {
        Ok(v) => v,
        Err(e) => view! {<p>{e.to_string()}</p>}.into_any(),
    }
}
fn make_layouts(error: RwSignal<String>) -> Result<AnyView, panes::PaneError> {
    let adaptive = station_search()?;
    let horizontal = Layout::row(["north", "west"])?;
    let vertical = Layout::col(["north", "west"])?;
    let exact = Layout::row(["left", "right"])?;
    let frame = RwSignal::new(Arc::new(exact.resolve(300., 48.)?));
    let exact = StoredValue::new_local(exact);
    let size = Callback::new(move |v: Viewport| {
        match exact
            .with_value(|layout| layout.resolve((v.width - 14.).max(0.), (v.height - 10.).max(0.)))
        {
            Ok(next) => frame.set(Arc::new(next)),
            Err(e) => error.set(e.to_string()),
        }
    });
    let panel = |id: panes::PanelId| view! {<span>{format!("Panel {}",id.raw())}</span>};
    Ok(view!{<div class="layouts">
 <div><CssPanels layout=horizontal scope=21 panel=panel/></div>
 <div><CssPanels layout=vertical scope=22 panel=panel/></div>
 <div><Measure on_resize=size><ResolvedPanels frame=frame origin=(7.,5.) panel=panel/></Measure></div>
 </div>{adaptive}}.into_any())
}

fn station_search() -> Result<impl IntoView, panes::PaneError> {
    let row = |width| Layout::row_with([("rail", fixed(width)), ("work", grow(1.))]);
    let narrow = row(0.)?;
    let rail = narrow.tree().panels_by_kind("rail").first().copied();
    let breakpoints = [(0, narrow), (800, row(192.)?)];
    let panel = move |id| match Some(id) == rail {
        true => view! {<strong>"Station monitor"</strong>}.into_any(),
        false => search_field().into_any(),
    };
    Ok(view! {
        <div id="adaptive" style="height:3em">
            <AdaptiveCssPanels breakpoints=breakpoints scope=24 panel=panel/>
        </div>
    })
}

fn search_field() -> Result<impl IntoView, panes::PaneError> {
    let layout = Layout::row_with([("rail", fixed(72.)), ("work", grow(1.))])?;
    let label = layout.tree().panels_by_kind("rail").first().copied();
    let panel = move |id| match Some(id) == label {
        true => view! {<label for="adaptive-search">"Search"</label>}.into_any(),
        false => view! {<input id="adaptive-search" style="box-sizing:border-box;width:100%"/>}
            .into_any(),
    };
    Ok(view! {<CssPanels layout=layout scope=25 panel=panel/>})
}

#[wasm_bindgen]
pub fn memory_bytes() -> u32 {
    use web_sys::js_sys::{ArrayBuffer, WebAssembly::Memory};
    wasm_bindgen::memory()
        .unchecked_into::<Memory>()
        .buffer()
        .unchecked_into::<ArrayBuffer>()
        .byte_length()
}
