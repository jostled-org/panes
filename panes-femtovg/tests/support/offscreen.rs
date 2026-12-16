use std::sync::{LazyLock, Mutex, MutexGuard, mpsc};

use femtovg::{Canvas, Color, renderer::WGPURenderer};
use thiserror::Error;

pub const WIDTH: u32 = 128;
pub const HEIGHT: u32 = 96;
const ROW_BYTES: u32 = WIDTH * 4;
const _: () = assert!(ROW_BYTES.is_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT));

#[derive(Debug, Error)]
pub enum SetupError {
    #[error("no offscreen graphics adapter available: {0}")]
    Adapter(#[from] wgpu::RequestAdapterError),
    #[error("failed to open graphics device: {0}")]
    Device(#[from] wgpu::RequestDeviceError),
}

#[derive(Debug, Error)]
pub enum RenderError {
    #[error(transparent)]
    Setup(#[from] &'static SetupError),
    #[error("a previous offscreen draw panicked while holding the device")]
    Poisoned,
    #[error("failed to initialize canvas: {0:?}")]
    Canvas(#[from] femtovg::ErrorKind),
    #[error("frame produced no commands")]
    EmptyFrame,
    #[error("waiting for graphics device failed: {0}")]
    Poll(#[from] wgpu::PollError),
    #[error("readback callback disconnected")]
    Disconnected(#[from] mpsc::RecvError),
    #[error("mapping readback buffer failed: {0}")]
    Map(#[from] wgpu::BufferAsyncError),
    #[error("reading mapped pixels failed: {0}")]
    Range(#[from] wgpu::MapRangeError),
}

struct Gpu {
    device: wgpu::Device,
    queue: wgpu::Queue,
}

impl Gpu {
    fn open() -> Result<Self, SetupError> {
        let instance = wgpu::Instance::default();
        let adapter = pollster::block_on(instance.request_adapter(&Default::default()))?;
        let (device, queue) = pollster::block_on(adapter.request_device(&Default::default()))?;
        Ok(Self { device, queue })
    }
}

// Avoid overlapping Vulkan setup and teardown on software drivers.
// Reuse the device and queue while giving each draw its own canvas.
static GPU: LazyLock<Result<Mutex<Gpu>, SetupError>> =
    LazyLock::new(|| Gpu::open().map(Mutex::new));

/// Each surface holds the device until readback or drop. Finish one before
/// opening another. Fields drop in order so the canvas releases its renderer
/// before the next test acquires the device.
pub struct Offscreen {
    pub canvas: Canvas<WGPURenderer>,
    gpu: MutexGuard<'static, Gpu>,
}

impl Offscreen {
    pub(super) fn device(&self) -> &wgpu::Device {
        &self.gpu.device
    }

    pub fn new() -> Result<Self, RenderError> {
        let gpu = GPU.as_ref()?.lock().map_err(|_| RenderError::Poisoned)?;
        let renderer = WGPURenderer::new(gpu.device.clone(), gpu.queue.clone());
        let mut canvas = Canvas::new(renderer)?;
        canvas.set_size(WIDTH, HEIGHT, 1.0);
        canvas.clear_rect(0, 0, WIDTH, HEIGHT, Color::black());
        Ok(Self { canvas, gpu })
    }

    pub fn read(mut self) -> Result<Box<[u8]>, RenderError> {
        let target = self.texture();
        let render = self
            .canvas
            .flush_to_output(&target)
            .ok_or(RenderError::EmptyFrame)?;
        let buffer = self.device().create_buffer(&wgpu::BufferDescriptor {
            label: Some("RGBA readback"),
            size: u64::from(ROW_BYTES * HEIGHT),
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        self.gpu
            .queue
            .submit([render, self.copy_pixels(&target, &buffer)]);
        self.map_pixels(&buffer)
    }

    fn texture(&self) -> wgpu::Texture {
        self.device().create_texture(&wgpu::TextureDescriptor {
            label: Some("Offscreen canvas"),
            size: wgpu::Extent3d {
                width: WIDTH,
                height: HEIGHT,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
            texture_binding_view_dimension: None,
        })
    }

    fn copy_pixels(&self, texture: &wgpu::Texture, buffer: &wgpu::Buffer) -> wgpu::CommandBuffer {
        let mut encoder = self.device().create_command_encoder(&Default::default());
        let layout = wgpu::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(ROW_BYTES),
            rows_per_image: Some(HEIGHT),
        };
        encoder.copy_texture_to_buffer(
            texture.as_image_copy(),
            wgpu::TexelCopyBufferInfo { buffer, layout },
            texture.size(),
        );
        encoder.finish()
    }

    fn map_pixels(&self, buffer: &wgpu::Buffer) -> Result<Box<[u8]>, RenderError> {
        let (sender, receiver) = mpsc::channel();
        buffer.map_async(wgpu::MapMode::Read, .., move |result| {
            // A failed poll can drop the receiver before this callback runs.
            drop(sender.send(result));
        });
        self.device().poll(wgpu::PollType::wait_indefinitely())?;
        receiver.recv()??;
        let pixels = Box::from(&*buffer.get_mapped_range(..)?);
        buffer.unmap();
        Ok(pixels)
    }
}
