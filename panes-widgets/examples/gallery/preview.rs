use femtovg::{
    Align, Canvas, ImageFlags, ImageSource, imgref::Img, renderer::WGPURenderer, rgb::RGBA8,
};
use palette_core::{
    Color,
    femtovg::{solid_paint, to_color},
};
use panes::{Layout, Rect};
use panes_widgets::{Action, Fit, Skin, Typeface, focus_frame, image, surface};
use pollster::block_on;
use std::{sync::mpsc, time::Duration};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum Failure {
    #[error("Missing gallery panel or GPU command")]
    Missing,
    #[error(transparent)]
    Layout(#[from] panes::PaneError),
    #[error(transparent)]
    Canvas(#[from] femtovg::ErrorKind),
    #[error(transparent)]
    Adapter(#[from] wgpu::RequestAdapterError),
    #[error(transparent)]
    Device(#[from] wgpu::RequestDeviceError),
    #[error(transparent)]
    Poll(#[from] wgpu::PollError),
    #[error(transparent)]
    Read(#[from] wgpu::BufferAsyncError),
    #[error(transparent)]
    Range(#[from] wgpu::MapRangeError),
    #[error(transparent)]
    Channel(#[from] mpsc::TryRecvError),
    #[error(transparent)]
    File(#[from] std::io::Error),
}

#[derive(Clone, Copy)]
pub enum Theme {
    Light,
    Dark,
}

impl Theme {
    fn colors(self) -> (Color, Color, Color) {
        let skin = match self {
            Self::Dark => Skin::dark(),
            Self::Light => Skin::light(),
        };
        (skin.background, skin.surface, skin.accent)
    }
}

pub fn write_ppm(path: &str, frame: &[u8]) -> Result<(), Failure> {
    use std::io::{BufWriter, Write};
    let mut file = BufWriter::new(std::fs::File::create(path)?);
    file.write_all(b"P6\n640 240\n255\n")?;
    for pixel in frame.as_chunks::<4>().0 {
        file.write_all(&pixel[..3])?;
    }
    file.flush()?;
    Ok(())
}

pub fn render(font: &str, time: &str, theme: Theme) -> Result<Box<[u8]>, Failure> {
    render_with(|canvas| {
        draw(canvas, font, time, theme)?;
        Ok(())
    })
}

pub fn render_with(
    paint: impl FnOnce(&mut Canvas<WGPURenderer>) -> Result<(), Failure>,
) -> Result<Box<[u8]>, Failure> {
    let adapter = block_on(wgpu::Instance::default().request_adapter(&Default::default()))?;
    let (device, queue) = block_on(adapter.request_device(&wgpu::DeviceDescriptor {
        required_limits: wgpu::Limits::downlevel_defaults(),
        ..Default::default()
    }))?;
    let target = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("Gallery"),
        size: wgpu::Extent3d {
            width: 640,
            height: 240,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    let mut canvas = Canvas::new(WGPURenderer::new(device.clone(), queue.clone()))?;
    paint(&mut canvas)?;
    let commands = canvas.flush_to_output(&target).ok_or(Failure::Missing)?;
    queue.submit([commands]).ok_or(Failure::Missing)?;
    read_pixels(&device, &queue, &target)
}

pub fn button_bounds(panel: Rect) -> Rect {
    Rect {
        x: panel.x + 28.,
        y: panel.y + 42.,
        w: panel.w - 56.,
        h: panel.h - 84.,
    }
}

pub fn draw(
    canvas: &mut Canvas<impl femtovg::Renderer>,
    font: &str,
    time: &str,
    theme: Theme,
) -> Result<Action<'static, u8>, Failure> {
    canvas.set_size(640, 240, 1.);
    let face = Typeface::load(canvas, font, 1.)?;
    let (background, card, ink) = theme.colors();
    canvas.clear_rect(0, 0, 640, 240, to_color(&background));
    let layout = Layout::row(["clock", "button"])?;
    let frame = panes_femtovg::resolve_layout(&layout, 640., 240.)?;
    let region = |name: &str| {
        frame
            .panels()
            .find(|panel| panel.kind == name)
            .map(|panel| *panel.rect)
            .ok_or(Failure::Missing)
    };
    let clock = region("clock")?;
    face.with_tabular_digits()
        .label(canvas, clock, time, 68., Align::Center, &ink)?;
    let bounds = button_bounds(region("button")?);
    let button = Action::new(bounds, "Listen", 0);
    surface(canvas, bounds, 16., &solid_paint(&card));
    let pixels = [
        RGBA8::new(44, 172, 179, 255),
        RGBA8::new(106, 90, 178, 255),
        RGBA8::new(47, 68, 152, 255),
        RGBA8::new(225, 109, 79, 255),
    ];
    let id = canvas.create_image(
        ImageSource::Rgba(Img::new(&pixels, 2, 2)),
        ImageFlags::empty(),
    )?;
    image(
        canvas,
        id,
        Rect {
            x: bounds.x + 21.,
            y: bounds.y + 43.,
            w: 70.,
            h: 70.,
        },
        Fit::Contain,
        14.,
    )?;
    face.label(
        canvas,
        Rect {
            x: bounds.x + 110.,
            w: bounds.w - 118.,
            ..bounds
        },
        button.label,
        34.,
        Align::Left,
        &ink,
    )?;
    if button.focused(Some(0)) {
        focus_frame(canvas, button.bounds, 16., 5., &ink, &background);
    }
    Ok(button)
}
fn read_pixels(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    target: &wgpu::Texture,
) -> Result<Box<[u8]>, Failure> {
    let buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size: 640 * 240 * 4,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut encoder = device.create_command_encoder(&Default::default());
    encoder.copy_texture_to_buffer(
        target.as_image_copy(),
        wgpu::TexelCopyBufferInfo {
            buffer: &buffer,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(640 * 4),
                rows_per_image: None,
            },
        },
        target.size(),
    );
    queue.submit([encoder.finish()]).ok_or(Failure::Missing)?;
    let (tx, rx) = mpsc::channel();
    let slice = buffer.slice(..);
    slice.map_async(wgpu::MapMode::Read, move |result| drop(tx.send(result)));
    device.poll(wgpu::PollType::Wait {
        submission_index: None,
        timeout: Some(Duration::from_secs(5)),
    })?;
    rx.try_recv()??;
    Ok(Box::from(&slice.get_mapped_range()?[..]))
}
