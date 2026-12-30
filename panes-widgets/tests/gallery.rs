#![cfg(feature = "femtovg")]

#[path = "../examples/gallery/preview.rs"]
pub mod preview;

use panes::Rect;
use panes_widgets::{Action, Role};
use preview::{Theme, render};

const FONT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fonts/lexend.ttf");

fn pixel(frame: &[u8], x: usize, y: usize) -> &[u8] {
    let start = (640 * y + x) * 4;
    &frame[start..start + 3]
}

fn check_labels(frame: &[u8], ink: &[u8]) {
    let has_ink = |x| (70..170).any(|y| pixel(frame, x, y) == ink);
    let mut clock = (0..320).filter(|&x| has_ink(x));
    let edges = clock.next().zip(clock.next_back());
    assert!(edges.is_some_and(|(left, right)| (left + right).abs_diff(320) <= 14));
    let caption = (449..600).find(|&x| has_ink(x));
    assert!(matches!(caption, Some(458..466)));
}

#[test]
fn themes_preserve_alignment_rounded_clip_and_one_focus_ring() -> Result<(), preview::Failure> {
    for theme in [Theme::Dark, Theme::Light] {
        let frame = render(FONT, "19:42", theme)?;
        let background = pixel(&frame, 0, 0);
        let surface = pixel(&frame, 360, 100);
        let ink = pixel(&frame, 341, 120);
        assert_ne!(ink, background);
        assert_ne!(surface, background);
        assert_ne!(surface, ink);
        check_labels(&frame, ink);

        // The image starts at (369, 85). Its rounded corner reveals the surface.
        assert_eq!(pixel(&frame, 370, 86), surface);
        assert_ne!(pixel(&frame, 380, 97), surface);
        assert_ne!(pixel(&frame, 380, 97), pixel(&frame, 428, 144));
        assert_eq!(pixel(&frame, 440, 120), surface);

        // A vertical cut through the button crosses the accent exactly twice.
        let hits: Vec<_> = (0..240).filter(|&y| pixel(&frame, 450, y) == ink).collect();
        assert_eq!(hits, (32..37).chain(203..208).collect::<Vec<_>>());
        assert_eq!(pixel(&frame, 450, 40), background);
        assert_eq!(pixel(&frame, 450, 200), background);
    }
    Ok(())
}

#[test]
fn canvas_and_host_agree_on_action_semantics() -> Result<(), preview::Failure> {
    let layout = panes::Layout::row(["clock", "button"])?;
    let resolved = layout.resolve(640., 240.)?;
    let panel: Rect = *resolved.panels().find(|p| p.kind == "button").unwrap().rect;
    let host = Action::new(preview::button_bounds(panel), "Listen", 0);
    let mut canvas = femtovg::Canvas::new(femtovg::renderer::Void)?;
    let drawn = preview::draw(&mut canvas, FONT, "19:42", Theme::Dark)?;
    assert_eq!((drawn.role(), drawn.label), (Role::Button, host.label));
    assert_eq!(drawn.bounds, host.bounds);
    for selection in [None, Some(0), Some(1)] {
        assert_eq!(drawn.focused(selection), host.focused(selection));
        assert_eq!(drawn.activate(selection), host.activate(selection));
    }
    Ok(())
}

#[path = "../examples/shared/canvas.rs"]
pub mod canvas;
#[path = "../examples/shared/dashboard.rs"]
pub mod dashboard;

#[test]
fn dashboard_separates_modal_from_rows_and_draws_a_station_heading() -> Result<(), preview::Failure>
{
    let mut board = dashboard::Dashboard::new().unwrap();
    board.filter("north").unwrap();
    board.send(panes_widgets::Input::Next).unwrap();
    board.send(panes_widgets::Input::Activate).unwrap();
    let frame = preview::render_with(|canvas| {
        canvas.set_size(640, 240, 1.);
        let face = panes_widgets::Typeface::load(canvas, FONT, 1.)?;
        canvas::draw(canvas, &board, face)?;
        Ok(())
    })?;
    let button = pixel(&frame, 440, 130);
    let row = pixel(&frame, 70, 90);
    assert!(row[2] < button[2]);
    assert_ne!(pixel(&frame, 145, 100), button);
    assert!((37..48).any(|y| (180..460).any(|x| pixel(&frame, x, y)[0] > 120)));
    Ok(())
}

#[path = "../examples/shared/widgets.rs"]
pub mod widgets;

#[test]
fn metal_or_vulkan_renders_each_control_within_its_clip() -> Result<(), preview::Failure> {
    let controls = widgets::gallery().unwrap();
    for batch in controls.chunks(4) {
        let frame = preview::render_with(|canvas| {
            canvas.set_size(640, 240, 1.);
            canvas.clear_rect(0, 0, 640, 240, femtovg::Color::rgb(0, 0, 0));
            let face = panes_widgets::Typeface::load(canvas, FONT, 1.)?;
            for (index, control) in batch.iter().enumerate() {
                let area = sample_area(index);
                control.draw(canvas, area, face, &panes_widgets::Skin::dark())?;
            }
            Ok(())
        })?;
        for (index, control) in batch.iter().enumerate() {
            let area = sample_area(index);
            let left = area.x as usize;
            let top = area.y as usize;
            let has_text =
                (top..top + 112).any(|y| (left..left + 312).any(|x| pixel(&frame, x, y)[1] > 100));
            assert!(has_text, "{} rendered no foreground", control.name);
            assert_eq!(pixel(&frame, left - 1, top + 50), [0, 0, 0]);
        }
    }
    Ok(())
}
fn sample_area(index: usize) -> Rect {
    Rect {
        x: (index % 2 * 320 + 4) as f32,
        y: (index / 2 * 120 + 4) as f32,
        w: 312.,
        h: 112.,
    }
}

#[test]
fn styled_frame_draws_keyed_images_and_readable_filled_focus() -> Result<(), preview::Failure> {
    use femtovg::{ImageFlags, ImageSource, imgref::Img, rgb::RGBA8};
    use panes_widgets::{
        CanvasStyle, ChoiceMode, Choices, FocusStyle, Item, Skin, Typeface, Widget,
    };

    let items = [Item::new(81, "First"), Item::new(55, "Second")];
    let choices = Choices::new(ChoiceMode::Sidebar, &items, Some(55)).unwrap();
    let widget = Widget::choices(2, "Stations", &choices).focus_part(0);
    let layout = panes::Layout::row(["list"])?;
    let panels = panes_femtovg::resolve_layout(&layout, 640., 240.)?;
    let frame = preview::render_with(|canvas| {
        canvas.set_size(640, 240, 1.);
        canvas.clear_rect(0, 0, 640, 240, femtovg::Color::rgb(0, 0, 0));
        let face = Typeface::load(canvas, FONT, 1.)?;
        let pixels = [RGBA8::new(197, 20, 41, 255); 4];
        let id = canvas.create_image(
            ImageSource::Rgba(Img::new(&pixels, 2, 2)),
            ImageFlags::empty(),
        )?;
        let style = CanvasStyle {
            focus: FocusStyle::Fill,
            text_size: 32.,
            radius: 16.,
            outer_gutter: 4.,
            label_gutter: 10.,
            image_size: 50.,
            ..CanvasStyle::default()
        };
        style.render(
            &panels,
            canvas,
            face,
            &Skin::dark(),
            |_| Some(&widget),
            |widget, row| ((widget, row) == (2, 81)).then_some(id),
        )?;
        Ok(())
    })?;
    assert_eq!(pixel(&frame, 5, 5), [0, 0, 0]);
    assert_eq!(pixel(&frame, 39, 60), [197, 20, 41]);
    assert_eq!(pixel(&frame, 68, 60), [159, 246, 206]);
    assert!((74..150).any(|x| pixel(&frame, x, 60) == [9, 19, 30]));
    assert_eq!(pixel(&frame, 500, 60), [159, 246, 206]);
    assert_eq!(pixel(&frame, 500, 180), [28, 49, 76]);
    assert_eq!(pixel(&frame, 5, 180), [159, 246, 206]);
    assert!((14..60).any(|x| pixel(&frame, x, 180) == [159, 246, 206]));
    Ok(())
}

#[test]
fn long_choice_columns_match_independently_ellipsized_labels() -> Result<(), preview::Failure> {
    use femtovg::Align;
    use panes_widgets::{CanvasStyle, ChoiceMode, Choices, Item, Skin, Typeface, Widget};
    let name = "A long name that will not fit";
    let value = "A long value that will not fit";
    let items = [Item::new(1, name).with_value(value)];
    let list = Choices::new(ChoiceMode::Sidebar, &items, None).unwrap();
    let view = Widget::choices(9, "Settings", &list);
    let frame = preview::render_with(|canvas| {
        canvas.set_size(640, 240, 1.);
        canvas.clear_rect(0, 0, 640, 240, femtovg::Color::rgb(28, 49, 76));
        let face = Typeface::load(canvas, FONT, 1.)?;
        let skin = Skin::dark();
        let style = CanvasStyle {
            text_size: 24.,
            value_size: 18.,
            ..CanvasStyle::default()
        };
        let row = Rect {
            x: 0.,
            y: 0.,
            w: 320.,
            h: 80.,
        };
        style.draw(&view, canvas, row, face, &skin)?;
        // The right half is the reference. Gutters leave 300 units for text.
        canvas.translate(320., 0.);
        let left = Rect {
            x: 7.,
            w: 180.,
            ..row
        };
        let right = Rect {
            x: 193.,
            w: 120.,
            ..row
        };
        face.label(canvas, left, name, 24., Align::Left, &skin.accent)?;
        face.label(canvas, right, value, 18., Align::Right, &skin.accent)?;
        Ok(())
    })?;
    for y in 15..65 {
        let start = (y * 640 + 7) * 4;
        let end = start + 306 * 4;
        // Allow subpixel rounding when rasterizing the same glyphs 320 pixels apart.
        let delta = frame[start..end]
            .iter()
            .zip(&frame[start + 1280..end + 1280])
            .map(|(a, b)| a.abs_diff(*b))
            .max()
            .unwrap();
        assert!(delta <= 2, "text differs by {delta} at y={y}");
    }
    Ok(())
}

#[test]
fn choice_icons_use_text_ink_and_preserve_transparency() -> Result<(), preview::Failure> {
    use femtovg::{ImageFlags, ImageSource, imgref::Img, rgb::RGBA8};
    use panes_widgets::{
        CanvasStyle, ChoiceMode, Choices, FocusStyle, Item, RowImage, Skin, Tone, Typeface, Widget,
    };
    let items = [
        Item::new(1, "Theme")
            .with_value("Ember")
            .with_tone(Tone::Error),
        Item::new(2, "Remove")
            .with_value("Ember")
            .with_tone(Tone::Error),
        Item {
            enabled: false,
            ..Item::new(3, "Locked")
                .with_value("Ember")
                .with_tone(Tone::Error)
        },
        Item::new(4, "Photo"),
    ];
    let choices = Choices::new(ChoiceMode::Sidebar, &items, Some(2)).unwrap();
    let widget = Widget::choices(9, "Settings", &choices).focus_part(0);
    let frame = preview::render_with(|canvas| {
        canvas.set_size(640, 240, 1.);
        let face = Typeface::load(canvas, FONT, 1.)?;
        let pixels = [RGBA8::new(17, 23, 42, 255), RGBA8::new(0, 0, 0, 0)];
        let id = canvas.create_image(
            ImageSource::Rgba(Img::new(&pixels, 2, 1)),
            ImageFlags::NEAREST,
        )?;
        let style = CanvasStyle {
            focus: FocusStyle::Fill,
            text_size: 24.,
            value_size: 32.,
            ..CanvasStyle::default()
        };
        let area = Rect {
            x: 0.,
            y: 0.,
            w: 640.,
            h: 240.,
        };
        style.draw_with_row_images(&widget, canvas, area, face, &Skin::dark(), |_, key| {
            Some(match key {
                4 => RowImage::Original(id),
                _ => RowImage::Icon(id),
            })
        })?;
        Ok(())
    })?;
    for (y, ink) in [
        (30, [9, 19, 30]),
        (90, [255, 171, 171]),
        (150, [169, 186, 203]),
    ] {
        assert_eq!(pixel(&frame, 15, y), ink);
        assert_eq!(pixel(&frame, 31, y), pixel(&frame, 340, y));
        assert!((45..160).any(|x| pixel(&frame, x, y) == ink));
        assert!((535..633).any(|x| pixel(&frame, x, y) == ink));
    }
    assert_eq!(pixel(&frame, 15, 210), [17, 23, 42]);
    assert_eq!(pixel(&frame, 31, 210), [28, 49, 76]);
    Ok(())
}

#[test]
fn styled_checkbox_scales_marks_and_reserves_the_ring() -> Result<(), preview::Failure> {
    use panes_widgets::{CanvasStyle, Checkbox, Skin, Typeface, Widget};
    let frame = preview::render_with(|canvas| {
        canvas.set_size(640, 240, 1.);
        canvas.clear_rect(0, 0, 640, 240, femtovg::Color::rgb(0, 0, 0));
        let face = Typeface::load(canvas, FONT, 1.)?;
        let widget = Widget::checkbox(1, "Weather", Checkbox::Checked).focused(true);
        let area = Rect {
            x: 20.,
            y: 10.,
            w: 300.,
            h: 80.,
        };
        let skin = Skin::dark();
        let style = CanvasStyle {
            outer_gutter: 4.,
            label_gutter: 10.,
            icon_size: 32.,
            ring_width: 4.,
            text_size: 28.,
            ..CanvasStyle::default()
        };
        style.draw(&widget, canvas, area, face, &skin)?;
        widget.draw(canvas, Rect { y: 110., ..area }, face, &skin)?;
        Ok(())
    })?;
    let accent = [159, 246, 206];
    let ring = |y| pixel(&frame, 200, y) == accent;
    assert_eq!(
        (10..23).filter(|&y| ring(y)).collect::<Vec<_>>(),
        [14, 15, 16, 17]
    );
    assert_eq!(
        (110..116).filter(|&y| ring(y)).collect::<Vec<_>>(),
        [111, 112]
    );
    assert_eq!(pixel(&frame, 44, 50), accent);
    assert_eq!(pixel(&frame, 76, 50), accent);
    assert_eq!(pixel(&frame, 32, 150), accent);
    assert_eq!(pixel(&frame, 48, 150), accent);
    Ok(())
}

#[test]
fn virtual_grid_clips_text_and_restores_the_canvas_for_neighbors() -> Result<(), preview::Failure> {
    use palette_core::femtovg::solid_paint;
    use panes_widgets::{CellKey, GridLabel, GridLayout, Skin, Typeface, VirtualGrid, surface};
    let mut grid = VirtualGrid::new(
        &[1, 2],
        &[3, 4],
        GridLayout {
            bounds: Rect {
                x: 20.,
                y: 20.,
                w: 180.,
                h: 72.,
            },
            row_height: 28.,
            column_width: 80.,
            row_header_width: 60.,
            column_header_height: 24.,
        },
    )
    .unwrap();
    grid.set_focus(Some(CellKey { row: 1, column: 3 })).unwrap();
    let view = grid.view().frame(15, "Clipped", |_| {
        Some(GridLabel::new("An overflowing label"))
    });
    let skin = Skin::dark();
    let frame = preview::render_with(|canvas| {
        canvas.set_size(640, 240, 1.);
        canvas.clear_rect(0, 0, 640, 240, femtovg::Color::rgb(240, 5, 245));
        let face = Typeface::load(canvas, FONT, 1.)?;
        view.draw(canvas, face, &skin, 22.)?;
        surface(
            canvas,
            Rect {
                x: 300.,
                y: 20.,
                w: 120.,
                h: 72.,
            },
            0.,
            &solid_paint(&skin.accent),
        );
        Ok(())
    })?;
    let accent = [skin.accent.r, skin.accent.g, skin.accent.b];
    assert_eq!(pixel(&frame, 82, 46), accent);
    assert_eq!(pixel(&frame, 320, 60), accent);
    assert!((20..92).all(|y| pixel(&frame, 200, y) == [240, 5, 245]));
    assert!((20..200).all(|x| pixel(&frame, x, 92) == [240, 5, 245]));
    Ok(())
}
