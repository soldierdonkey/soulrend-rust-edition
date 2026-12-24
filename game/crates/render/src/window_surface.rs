//! The part of a window that is drawn on. `Gpu::with_surface` makes it.

#[cfg(test)]
mod tests;

use std::time::{Duration, Instant};

use wgpu::{
    Adapter, CompositeAlphaMode, CurrentSurfaceTexture, PresentMode, Surface, SurfaceColorSpace,
    SurfaceConfiguration, TextureFormat, TextureUsages,
};

use crate::canvas::Canvas;
use crate::color::BLACK;
use crate::gpu::{Gpu, GpuError};
use crate::painter::{Painter, TARGET_FORMATS};

/// Makes a surface for the window, the first time and whenever one is lost.
pub(crate) type Connect = Box<dyn Fn() -> Result<Surface<'static>, GpuError>>;

pub struct WindowSurface {
    gpu: Gpu,
    surface: Surface<'static>,
    connect: Connect,
    /// Its size is 0x0 until the first picture.
    config: SurfaceConfiguration,
}

impl WindowSurface {
    pub(crate) fn new(
        gpu: &Gpu,
        adapter: &Adapter,
        surface: Surface<'static>,
        connect: Connect,
        vsync: bool,
    ) -> Result<Self, GpuError> {
        let offered = surface.get_capabilities(adapter);
        let format = choose_format(&offered.formats).ok_or_else(|| {
            GpuError::Surface(format!("it offers only the formats {:?}.", offered.formats))
        })?;
        let present_mode = choose_present_mode(&offered.present_modes, vsync).ok_or_else(|| {
            GpuError::Surface(format!(
                "without vsync it needs the present mode Immediate or Mailbox, and it offers only {:?}.",
                offered.present_modes
            ))
        })?;
        let config = SurfaceConfiguration {
            usage: TextureUsages::RENDER_ATTACHMENT,
            format,
            // macOS would otherwise convert the colours from sRGB to the
            // display's own, which dulls them on a wide-gamut display.
            color_space: if cfg!(target_os = "macos") {
                SurfaceColorSpace::PassThrough
            } else {
                SurfaceColorSpace::Auto
            },
            width: 0,
            height: 0,
            present_mode,
            desired_maximum_frame_latency: 2,
            alpha_mode: CompositeAlphaMode::Auto,
            view_formats: Vec::new(),
        };
        Ok(Self {
            gpu: gpu.clone(),
            surface,
            connect,
            config,
        })
    }

    /// Draws a picture on a black window of this size, in the display's pixels,
    /// and shows it. This waits for the display when pictures come faster than
    /// it can show them, unless vsync is off, and returns how long it waited.
    ///
    /// `None` means that nothing was drawn: the window is hidden, its surface has
    /// just been set up again, or the display had no room for a picture in time.
    /// That last one can take a second (on Vulkan); the others don't wait. Try
    /// again a little later.
    pub fn show(
        &mut self,
        painter: &Painter,
        (width, height): (u32, u32),
        draw: impl FnOnce(&mut Canvas),
    ) -> Option<Duration> {
        // A minimised window on Windows. A surface can't have this size.
        if width == 0 || height == 0 {
            return None;
        }
        if (self.config.width, self.config.height) != (width, height) {
            (self.config.width, self.config.height) = (width, height);
            self.configure();
        }
        let asked = Instant::now();
        let texture = self.surface.get_current_texture();
        let waited = asked.elapsed();
        let (frame, still_fits) = match texture {
            CurrentSurfaceTexture::Success(frame) => (frame, true),
            CurrentSurfaceTexture::Suboptimal(frame) => (frame, false),
            CurrentSurfaceTexture::Occluded | CurrentSurfaceTexture::Timeout => return None,
            CurrentSurfaceTexture::Outdated => {
                self.configure();
                return None;
            }
            CurrentSurfaceTexture::Lost => {
                self.reconnect();
                return None;
            }
            // wgpu has already panicked with the reason.
            CurrentSurfaceTexture::Validation => {
                panic!("Graphics Error: The window's surface was used wrongly.")
            }
        };
        let mut canvas = Canvas::new(painter, &frame.texture, BLACK);
        draw(&mut canvas);
        canvas.finish();
        self.gpu.queue.present(frame);
        if !still_fits {
            self.configure();
        }
        Some(waited)
    }

    fn configure(&self) {
        self.surface.configure(&self.gpu.device, &self.config);
    }

    /// Panics if the window can't be drawn to any more.
    fn reconnect(&mut self) {
        self.surface = (self.connect)().unwrap_or_else(|e| panic!("{e}"));
        self.configure();
    }
}

/// Vsync is `Fifo`, which every driver has. Without it, `Immediate`, or else
/// `Mailbox`, which drops the pictures that the display has no time for. `None`
/// if neither is offered: a run that kept vsync all the same would give wrong
/// frame times.
fn choose_present_mode(offered: &[PresentMode], vsync: bool) -> Option<PresentMode> {
    if vsync {
        return Some(PresentMode::Fifo);
    }
    [PresentMode::Immediate, PresentMode::Mailbox]
        .into_iter()
        .find(|mode| offered.contains(mode))
}

/// By name, because the first format a window offers can be an sRGB one, which
/// would change every colour.
fn choose_format(offered: &[TextureFormat]) -> Option<TextureFormat> {
    TARGET_FORMATS
        .into_iter()
        .find(|format| offered.contains(format))
}
