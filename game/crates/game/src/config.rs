use winit::window::{Fullscreen, Window, WindowAttributes};

/// Fullscreen on the display that is in use, with no change of its resolution.
/// The window has a title bar and can be resized if the player leaves
/// fullscreen.
pub fn window_attributes() -> WindowAttributes {
    let attributes = Window::default_attributes()
        .with_title("Soulrend Rust Edition")
        .with_fullscreen(Some(Fullscreen::Borderless(None)));
    // A click that brings the window forward would otherwise also press what is
    // under the mouse.
    #[cfg(target_os = "macos")]
    let attributes = {
        use winit::platform::macos::WindowAttributesExtMacOS;
        attributes.with_accepts_first_mouse(false)
    };
    attributes
}
