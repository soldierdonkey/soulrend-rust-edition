//! The graphics device, through wgpu. It opens with a window's surface or with
//! no window at all, and everything drawn goes through it.

#[cfg(test)]
mod tests;

use std::sync::mpsc;

use wgpu::{
    Adapter, Backends, BufferDescriptor, BufferUsages, COPY_BYTES_PER_ROW_ALIGNMENT,
    DeviceDescriptor, DeviceLostReason, Instance, InstanceDescriptor, Limits, MapMode, PollType,
    PowerPreference, RequestAdapterOptions, Surface, SurfaceTarget, TexelCopyBufferInfo,
    TexelCopyBufferLayout, Texture,
};

use crate::painter::FORMAT;
use crate::pixels::Pixels;
use crate::window_surface::{Connect, WindowSurface};

/// An open graphics device, and the queue its work goes to.
#[derive(Debug, Clone)]
pub struct Gpu {
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
}

impl Gpu {
    /// With no window, for tests and headless runs.
    pub fn headless() -> Result<Self, GpuError> {
        let (gpu, _) = Self::open(&new_instance(Backends::all()), None)?;
        Ok(gpu)
    }

    /// With a surface that shows what is drawn in `window`. The surface comes
    /// first, so that the adapter chosen is one that can draw to it. On macOS,
    /// call this on the main thread.
    ///
    /// With `vsync`, pictures are shown at the display's pace. Without it, as
    /// fast as they are made, to measure that. It is an error if the driver can't.
    pub fn with_surface<W>(window: W, vsync: bool) -> Result<(Self, WindowSurface), GpuError>
    where
        W: Into<SurfaceTarget<'static>> + Clone + 'static,
    {
        let instance = new_instance(Backends::all());
        let connect: Connect = Box::new({
            let instance = instance.clone();
            move || {
                instance
                    .create_surface(window.clone())
                    .map_err(|e| GpuError::Surface(e.to_string()))
            }
        });
        let surface = connect()?;
        let (gpu, adapter) = Self::open(&instance, Some(&surface))?;
        let surface = WindowSurface::new(&gpu, &adapter, surface, connect, vsync)?;
        Ok((gpu, surface))
    }

    /// Waits for the graphics device to finish, and copies the texture out.
    /// The texture is `painter::FORMAT`, and was made with `COPY_SRC`.
    pub fn read(&self, texture: &Texture) -> Pixels {
        assert_eq!(
            texture.format(),
            FORMAT,
            "Graphics Error: Only a {FORMAT:?} texture can be read"
        );
        let (width, height) = (texture.width(), texture.height());
        let row = width * 4;
        // A copied row takes up a multiple of 256 bytes. The rest is a gap.
        let padded_row = row.next_multiple_of(COPY_BYTES_PER_ROW_ALIGNMENT);
        let buffer = self.device.create_buffer(&BufferDescriptor {
            label: Some("read"),
            size: u64::from(padded_row) * u64::from(height),
            usage: BufferUsages::COPY_DST | BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut encoder = self.device.create_command_encoder(&Default::default());
        encoder.copy_texture_to_buffer(
            texture.as_image_copy(),
            TexelCopyBufferInfo {
                buffer: &buffer,
                layout: TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(padded_row),
                    rows_per_image: None,
                },
            },
            texture.size(),
        );
        self.queue.submit([encoder.finish()]);

        let (sender, receiver) = mpsc::channel();
        buffer.map_async(MapMode::Read, .., move |result| {
            let _ = sender.send(result);
        });
        let failed = "Graphics Error: Could not read a texture";
        self.device
            .poll(PollType::wait_indefinitely())
            .expect(failed);
        // Another thread's `poll` may be the one that calls back, so wait.
        receiver.recv().expect(failed).expect(failed);
        let padded = buffer.get_mapped_range(..).expect(failed);
        let rows: Vec<&[u8]> = padded
            .chunks_exact(padded_row as usize)
            .map(|padded_row| &padded_row[..row as usize])
            .collect();
        Pixels::new(width, height, rows.concat())
    }

    fn open(
        instance: &Instance,
        surface: Option<&Surface<'_>>,
    ) -> Result<(Self, Adapter), GpuError> {
        // For checks on a machine with no driver (`check.sh --no-graphics`). It
        // makes a test that draws fail there even if the machine has one.
        if cfg!(no_graphics) {
            return Err(GpuError::NoAdapter("Built with no_graphics.".into()));
        }
        let adapter = pollster::block_on(instance.request_adapter(&RequestAdapterOptions {
            // Sorts a software driver last, so it is used only if there is no GPU.
            power_preference: PowerPreference::HighPerformance,
            compatible_surface: surface,
            ..Default::default()
        }))
        .map_err(|e| GpuError::NoAdapter(e.to_string()))?;

        let (device, queue) = pollster::block_on(adapter.request_device(&DeviceDescriptor {
            label: Some("soulrend"),
            // Low limits, so weak drivers will do, but textures as large as the
            // adapter allows: a window can be wider than the low limit of 2048.
            required_limits: Limits::downlevel_defaults().using_resolution(adapter.limits()),
            ..Default::default()
        }))
        .map_err(|e| GpuError::Device(e.to_string()))?;

        // wgpu reports a lost device only here. Without this the game would go
        // on running with a frozen picture.
        device.set_device_lost_callback(|reason, message| {
            if reason != DeviceLostReason::Destroyed {
                panic!("Graphics Error: The graphics device was lost: {message}");
            }
        });

        Ok((Self { device, queue }, adapter))
    }
}

fn new_instance(backends: Backends) -> Instance {
    Instance::new(InstanceDescriptor {
        backends,
        ..InstanceDescriptor::new_without_display_handle()
    })
}

/// Why there is no `Gpu`. Each holds wgpu's own message.
#[derive(Debug, Clone)]
pub enum GpuError {
    /// Neither a GPU nor a software driver, or none that can draw to the window.
    NoAdapter(String),
    /// The window can't be drawn to.
    Surface(String),
    /// There is an adapter, but it didn't open.
    Device(String),
}

impl std::fmt::Display for GpuError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NoAdapter(message) => write!(
                f,
                "Graphics Error: No graphics adapter found. Drawing needs a GPU or a software graphics driver. {message}"
            ),
            Self::Surface(message) => {
                write!(f, "Graphics Error: Could not draw to the window: {message}")
            }
            Self::Device(message) => {
                write!(
                    f,
                    "Graphics Error: Could not open the graphics adapter: {message}"
                )
            }
        }
    }
}
