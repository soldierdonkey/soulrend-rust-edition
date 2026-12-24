//! Images in memory.

#[cfg(test)]
mod tests;

use std::io::Cursor;

use png::{
    BitDepth, ColorType, Compression, Decoder, DecodingError, Encoder, EncodingError,
    Transformations,
};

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

    /// Encodes as a PNG with 8 bits a channel. The numbers are kept as they are,
    /// and the file names no gamma or colour profile.
    pub fn to_png(&self) -> Result<Vec<u8>, EncodingError> {
        let mut file = Vec::new();
        let mut encoder = Encoder::new(&mut file, self.width, self.height);
        encoder.set_color(ColorType::Rgba);
        encoder.set_depth(BitDepth::Eight);
        encoder.set_compression(Compression::Fast);
        let mut writer = encoder.write_header()?;
        writer.write_image_data(&self.bytes)?;
        writer.finish()?;
        Ok(file)
    }

    /// Decodes a PNG of any colour type and depth. The numbers are the file's
    /// own: a gamma or colour profile in it is ignored. 16-bit channels lose
    /// their low byte.
    pub fn from_png(bytes: &[u8]) -> Result<Self, DecodingError> {
        let mut decoder = Decoder::new(Cursor::new(bytes));
        // Eight bits a channel, colours instead of palette numbers, and alpha.
        decoder
            .set_transformations(Transformations::normalize_to_color8() | Transformations::ALPHA);
        let mut reader = decoder.read_info()?;
        let size = reader
            .output_buffer_size()
            .ok_or(DecodingError::LimitsExceeded)?;
        let mut decoded = vec![0; size];
        let info = reader.next_frame(&mut decoded)?;
        let bytes = match info.color_type {
            ColorType::GrayscaleAlpha => decoded
                .chunks_exact(2)
                .flat_map(|pixel| [pixel[0], pixel[0], pixel[0], pixel[1]])
                .collect(),
            // Four channels already: `ALPHA` leaves only these two types.
            _ => decoded,
        };
        Ok(Self::new(info.width, info.height, bytes))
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
