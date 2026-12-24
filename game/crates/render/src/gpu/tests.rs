use super::*;
use data::consts::LOGICAL_WIDTH;
use wgpu::rwh::{DisplayHandle, HandleError, HasDisplayHandle, HasWindowHandle, WindowHandle};

/// A window that has no handle to give.
#[derive(Clone)]
struct NoWindow;

impl HasWindowHandle for NoWindow {
    fn window_handle(&self) -> Result<WindowHandle<'_>, HandleError> {
        Err(HandleError::Unavailable)
    }
}

impl HasDisplayHandle for NoWindow {
    fn display_handle(&self) -> Result<DisplayHandle<'_>, HandleError> {
        Err(HandleError::Unavailable)
    }
}

/// Needs a GPU or a software driver, and fails on a machine with neither.
#[test]
#[cfg_attr(no_graphics, ignore = "draws")]
fn opens_with_no_window() {
    let gpu = Gpu::headless().unwrap_or_else(|e| panic!("{e}"));
    assert!(gpu.device.limits().max_texture_dimension_2d >= LOGICAL_WIDTH as u32);
}

#[test]
fn no_adapter_is_an_error_that_says_so() {
    // With no backend to ask, wgpu finds no adapter on any machine.
    let error = Gpu::open(&new_instance(Backends::empty()), None).unwrap_err();
    assert!(matches!(error, GpuError::NoAdapter(_)), "{error}");
    assert!(error.to_string().contains("No graphics adapter found"));
}

#[test]
fn a_window_with_no_handle_is_an_error() {
    let error = Gpu::with_surface(NoWindow, true).err().unwrap();
    assert!(matches!(error, GpuError::Surface(_)), "{error}");
}
