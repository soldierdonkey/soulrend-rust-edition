use super::*;

/// A PNG of this kind. `data` is its rows as they are stored: packed, with
/// 16-bit numbers high byte first.
fn encode(
    (width, height): (u32, u32),
    color: ColorType,
    depth: BitDepth,
    palette: Option<&'static [u8]>,
    transparency: Option<&'static [u8]>,
    data: &[u8],
) -> Vec<u8> {
    let mut file = Vec::new();
    let mut encoder = Encoder::new(&mut file, width, height);
    encoder.set_color(color);
    encoder.set_depth(depth);
    if let Some(palette) = palette {
        encoder.set_palette(palette);
    }
    if let Some(transparency) = transparency {
        encoder.set_trns(transparency);
    }
    let mut writer = encoder.write_header().unwrap();
    writer.write_image_data(data).unwrap();
    writer.finish().unwrap();
    file
}

/// Each pixel of a decoded PNG.
fn decoded(file: &[u8]) -> Vec<[u8; 4]> {
    let pixels = Pixels::from_png(file).unwrap();
    let pixels = pixels.bytes.chunks_exact(4);
    pixels.map(|pixel| pixel.try_into().unwrap()).collect()
}

#[test]
fn rgba_is_kept_as_it_is() {
    // The see-through pixel keeps its colour.
    let data = [1, 2, 3, 255, 4, 5, 6, 0, 7, 8, 9, 128, 10, 11, 12, 1];
    let file = encode((2, 2), ColorType::Rgba, BitDepth::Eight, None, None, &data);
    let pixels = Pixels::from_png(&file).unwrap();
    assert_eq!((pixels.width, pixels.height), (2, 2));
    assert_eq!(pixels.bytes, data);
}

#[test]
fn rgb_becomes_opaque() {
    let data = [1, 2, 3, 4, 5, 6];
    let file = encode((2, 1), ColorType::Rgb, BitDepth::Eight, None, None, &data);
    assert_eq!(decoded(&file), [[1, 2, 3, 255], [4, 5, 6, 255]]);
}

/// A PNG can name one colour that is see-through.
#[test]
fn rgb_with_a_see_through_colour() {
    let data = [1, 2, 3, 4, 5, 6];
    let key = Some(&[0, 4, 0, 5, 0, 6][..]);
    let file = encode((2, 1), ColorType::Rgb, BitDepth::Eight, None, key, &data);
    assert_eq!(decoded(&file), [[1, 2, 3, 255], [4, 5, 6, 0]]);
}

#[test]
fn a_palette_gives_its_colours() {
    let palette = Some(&[1, 2, 3, 4, 5, 6, 7, 8, 9][..]);
    let indexed = |depth, transparency, data: &[u8]| {
        let file = encode(
            (3, 1),
            ColorType::Indexed,
            depth,
            palette,
            transparency,
            data,
        );
        decoded(&file)
    };
    let opaque = [[7, 8, 9, 255], [1, 2, 3, 255], [4, 5, 6, 255]];
    assert_eq!(indexed(BitDepth::Eight, None, &[2, 0, 1]), opaque);
    // The same numbers in two bits each.
    assert_eq!(indexed(BitDepth::Two, None, &[0b10_00_01_00]), opaque);
    // A colour with no alpha of its own is opaque.
    assert_eq!(
        indexed(BitDepth::Eight, Some(&[0, 128]), &[2, 0, 1]),
        [[7, 8, 9, 255], [1, 2, 3, 0], [4, 5, 6, 128]]
    );
}

#[test]
fn grey_fills_red_green_and_blue() {
    let grey = |color, depth, data: &[u8]| decoded(&encode((2, 1), color, depth, None, None, data));
    let (plain, with_alpha) = (ColorType::Grayscale, ColorType::GrayscaleAlpha);
    assert_eq!(
        grey(plain, BitDepth::Eight, &[0, 200]),
        [[0, 0, 0, 255], [200, 200, 200, 255]]
    );
    // One bit: black, then white.
    assert_eq!(
        grey(plain, BitDepth::One, &[0b01_000000]),
        [[0, 0, 0, 255], [255, 255, 255, 255]]
    );
    assert_eq!(
        grey(with_alpha, BitDepth::Eight, &[9, 0, 200, 128]),
        [[9, 9, 9, 0], [200, 200, 200, 128]]
    );
}

#[test]
fn sixteen_bits_lose_the_low_byte() {
    let data = [1, 0, 2, 255, 3, 127, 255, 255];
    let file = encode(
        (1, 1),
        ColorType::Rgba,
        BitDepth::Sixteen,
        None,
        None,
        &data,
    );
    assert_eq!(decoded(&file), [[1, 2, 3, 255]]);
}

#[test]
fn a_broken_file_is_an_error() {
    let file = encode((2, 1), ColorType::Rgb, BitDepth::Eight, None, None, &[9; 6]);
    assert!(Pixels::from_png(b"not a PNG").is_err());
    assert!(Pixels::from_png(&[]).is_err());
    // Cut off in the middle of the pixels: 8 bytes of signature, 25 of header,
    // 8 before the data.
    assert!(Pixels::from_png(&file[..45]).is_err());
}

#[test]
fn a_png_gives_back_the_same_pixels() {
    // Every kind of alpha. The see-through pixel keeps its colour.
    let data = vec![
        1, 2, 3, 255, 4, 5, 6, 0, 7, 8, 9, 128, 10, 11, 12, 1, 255, 0, 255, 255, 0, 0, 0, 0,
    ];
    let pixels = Pixels::new(3, 2, data);
    let file = pixels.to_png().unwrap();
    assert!(Pixels::from_png(&file).unwrap() == pixels);
}

/// A viewer would change the colours by one.
#[test]
fn a_png_names_no_colour_profile() {
    let file = Pixels::new(1, 1, vec![9; 4]).to_png().unwrap();
    let reader = Decoder::new(Cursor::new(&file)).read_info().unwrap();
    let info = reader.info();
    assert!(info.srgb.is_none() && info.gama_chunk.is_none() && info.icc_profile.is_none());
}

#[test]
fn an_image_with_no_size_is_an_error() {
    assert!(Pixels::new(0, 0, Vec::new()).to_png().is_err());
}
