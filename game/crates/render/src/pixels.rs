//! Images in memory.

/// An image, as a PNG is decoded to or a texture is read back to.
#[derive(Clone, PartialEq, Eq)]
pub struct Pixels {
    pub width: u32,
    pub height: u32,
    /// Red, green, blue and alpha for each pixel, in rows from the top, with
    /// no gaps. A sprite's colour isn't multiplied by its alpha.
    pub bytes: Vec<u8>,
}

impl Pixels {
    /// Panics if `bytes` isn't four for each pixel.
    pub fn new(width: u32, height: u32, bytes: Vec<u8>) -> Self {
        assert_eq!(
            bytes.len(),
            width as usize * height as usize * 4,
            "an image of {width}x{height} has the wrong number of bytes"
        );
        Self {
            width,
            height,
            bytes,
        }
    }

    pub fn get(&self, x: u32, y: u32) -> [u8; 4] {
        assert!(x < self.width && y < self.height, "{x},{y} is outside");
        let start = (y as usize * self.width as usize + x as usize) * 4;
        self.bytes[start..start + 4].try_into().unwrap()
    }
}

/// The size only: the bytes would fill the screen.
impl std::fmt::Debug for Pixels {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Pixels({}x{})", self.width, self.height)
    }
}
