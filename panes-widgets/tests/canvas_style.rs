#![cfg(feature = "femtovg")]

use panes::Rect;
use panes_widgets::{
    CanvasStyle, ChoiceMode, Choices, FocusStyle, Input, Intent, Item, Scale, Slider, Widget,
};

const AREA: Rect = Rect {
    x: 20.,
    y: 10.,
    w: 300.,
    h: 80.,
};

#[test]
fn slider_uses_styled_track_for_touch_and_pointer() {
    let model = Slider::new(Scale::new(0, 100, 1).unwrap(), 0).unwrap();
    let view = Widget::slider(1, "Volume", &model).focused(true);
    let ring = CanvasStyle {
        ring_width: 4.,
        outer_gutter: 4.,
        label_gutter: 10.,
        ..CanvasStyle::default()
    };
    // The 276-unit inner area starts at 32. The track starts at 44 and spans 159.4.
    assert_eq!(
        ring.input(&view, AREA, Input::Touch(123.7, 50.)),
        Some(Intent::Set(50))
    );
    assert_eq!(
        ring.input(&view, AREA, Input::Pointer(203.4, 50.)),
        Some(Intent::Set(100))
    );
    let fill = CanvasStyle {
        focus: FocusStyle::Fill,
        ..ring
    };
    assert_eq!(
        fill.input(&view, AREA, Input::Pointer(120.9, 50.)),
        Some(Intent::Set(50))
    );
    assert_eq!(fill.input(&view, AREA, Input::Touch(19., 50.)), None);
    assert_eq!(
        fill.input(&view, Rect { w: 10., ..AREA }, Input::Touch(22., 50.)),
        None
    );
}

#[test]
fn a_row_image_and_label_share_the_whole_row_target() {
    let items = [Item::new(81, "First"), Item::new(55, "Second")];
    let model = Choices::new(ChoiceMode::Sidebar, &items, Some(81)).unwrap();
    let view = Widget::choices(2, "Stations", &model).focused(true);
    let style = CanvasStyle {
        image_size: 30.,
        label_gutter: 8.,
        ..CanvasStyle::default()
    };
    for x in [45., 120.] {
        assert_eq!(
            style.input(&view, AREA, Input::Touch(x, 30.)),
            Some(Intent::Choose(81))
        );
        assert_eq!(
            style.input(&view, AREA, Input::Pointer(x, 70.)),
            Some(Intent::Choose(55))
        );
    }
}

#[test]
fn a_slider_with_no_painted_body_has_no_drag_target() {
    let model = Slider::new(Scale::new(0, 100, 1).unwrap(), 0).unwrap();
    let view = Widget::slider(1, "Volume", &model).focused(true);
    let area = Rect { h: 8., ..AREA };
    assert_eq!(view.canvas_input(area, Input::Touch(100., 14.)), None);
}

#[test]
fn custom_skins_keep_contrast_on_both_light_and_dark_fills() {
    use panes_widgets::Skin;
    for mut skin in [Skin::dark(), Skin::light()] {
        assert_eq!(skin.on_accent(), skin.background);
        skin.background = skin.accent;
        assert!(skin.on_accent().contrast_ratio(&skin.accent) >= 4.5);
    }
}

#[test]
fn stale_image_handles_report_the_canvas_error() {
    use femtovg::{Canvas, ImageFlags, ImageSource, imgref::Img, renderer::Void, rgb::RGBA8};
    use panes_widgets::{Skin, Typeface};
    let mut canvas = Canvas::new(Void).unwrap();
    canvas.set_size(640, 240, 1.);
    let face = Typeface::from_bytes(&mut canvas, include_bytes!("fonts/lexend.ttf"), 1.).unwrap();
    let pixel = [RGBA8::new(1, 2, 3, 255)];
    let id = canvas
        .create_image(
            ImageSource::Rgba(Img::new(&pixel, 1, 1)),
            ImageFlags::empty(),
        )
        .unwrap();
    canvas.delete_image(id);
    let items = [Item::new(17, "Music")];
    let model = Choices::new(ChoiceMode::Sidebar, &items, None).unwrap();
    let widget = Widget::choices(95, "Channels", &model);
    let style = CanvasStyle::default();
    let result = style.draw_with_images(
        &widget,
        &mut canvas,
        AREA,
        face,
        &Skin::dark(),
        |widget, key| {
            assert_eq!((widget, key), (95, 17));
            Some(id)
        },
    );
    assert!(matches!(result, Err(femtovg::ErrorKind::ImageIdNotFound)));
    style
        .draw(&widget, &mut canvas, AREA, face, &Skin::dark())
        .unwrap();
}
