use super::*;
use PresentMode::{Fifo, FifoRelaxed, Immediate, Mailbox};
use TextureFormat::{Bgra8Unorm, Bgra8UnormSrgb, Rgba8Unorm, Rgba8UnormSrgb, Rgba16Float};

/// The rest of this file needs a real window.
#[test]
fn an_srgb_format_is_never_chosen() {
    // As DirectX 12 lists them.
    let offered = [Bgra8UnormSrgb, Bgra8Unorm, Rgba8UnormSrgb, Rgba8Unorm];
    assert_eq!(choose_format(&offered), Some(Bgra8Unorm));
    assert_eq!(
        choose_format(&[Rgba8UnormSrgb, Rgba8Unorm]),
        Some(Rgba8Unorm)
    );
    assert_eq!(choose_format(&[Bgra8UnormSrgb, Rgba16Float]), None);
}

#[test]
fn without_vsync_no_mode_that_waits_is_chosen() {
    for (offered, expected) in [
        // As macOS lists them.
        (&[Fifo, Immediate][..], Some(Immediate)),
        (&[Mailbox, Fifo], Some(Mailbox)),
        (&[Mailbox, Fifo, Immediate], Some(Immediate)),
        (&[Fifo, FifoRelaxed], None),
    ] {
        assert_eq!(choose_present_mode(offered, false), expected);
        assert_eq!(choose_present_mode(offered, true), Some(Fifo));
    }
}
