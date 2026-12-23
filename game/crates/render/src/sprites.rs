//! The textures and the font, made from the embedded files. They need the
//! window's graphics context, so `init` runs after it exists and after
//! `data::assets::init`.

use std::collections::HashMap;
use std::sync::OnceLock;

use data::assets::{self, Registry};
use data::palette::{ModularSprite, Palette};
use macroquad::prelude::{
    FilterMode, Font, Image, ImageFormat, Texture2D, load_ttf_font_from_bytes,
};

use crate::color::BLANK;
use crate::hex_to_color::hex_to_color;

static SPRITES: Registry<Texture2D> = Registry::new();
static FONT: OnceLock<Font> = OnceLock::new();

pub fn get(key: &str) -> Option<&'static Texture2D> {
    SPRITES.get(key)
}

/// Panics naming the missing sprite and the closest keys.
pub fn missing(key: &str) -> ! {
    data::global_panic!(missing "sprites", key, SPRITES.find_similar(key, 3))
}

/// The game's one font, if it loaded.
pub fn font() -> Option<&'static Font> {
    FONT.get()
}

pub fn init() {
    let mut sprites: HashMap<String, Texture2D> = assets::files_with_extension("png")
        .into_iter()
        .map(|(key, bytes)| {
            let texture = Texture2D::from_file_with_format(bytes, Some(ImageFormat::Png));
            texture.set_filter(FilterMode::Nearest);
            (key, texture)
        })
        .collect();

    let baked: Vec<(String, Texture2D)> = assets::modularsprite::iter()
        .map(|(key, sprite)| (key.clone(), bake(sprite, &sprites)))
        .collect();
    sprites.extend(baked);
    SPRITES.init(sprites);

    match assets::file("config/font.ttf") {
        Some(bytes) => match load_ttf_font_from_bytes(bytes) {
            Ok(mut font) => {
                font.set_filter(FilterMode::Nearest);
                if FONT.set(font).is_err() {
                    eprintln!("Warning: Font registry layer was initialized twice.");
                }
            }
            Err(e) => eprintln!("Error: Failed to parse 'config/font.ttf': {e:?}"),
        },
        None => eprintln!(
            "Warning: Font file 'config/font.ttf' was not found inside the assets directory."
        ),
    }
}

pub fn print_counts() {
    println!("  {:<24} {}", "Sprites:", SPRITES.len());
    println!(
        "  Font Global:             {}",
        if FONT.get().is_some() { "✅" } else { "❌" }
    );
}

pub fn dump_keys() {
    SPRITES.dump_keys("SPRITES");
}

/// Generate a texture from grayscale image templates, coloured by palette.
fn bake(sprite: &ModularSprite, sprites: &HashMap<String, Texture2D>) -> Texture2D {
    let base = |key: &str| {
        sprites
            .get(key)
            .unwrap_or_else(|| panic!("Registry Error: Could not find sprites '{key}'."))
    };
    // Check if more than one layer exist
    if sprite.layers.is_empty() {
        data::global_panic!(empty "ModularSprite", sprite)
    }
    let layer_list: Vec<(&Texture2D, &Palette)> = sprite
        .layers
        .iter()
        .map(|layer| {
            (
                base(&layer.base),
                assets::palette::get(&layer.palette)
                    .unwrap_or_else(|| data::global_panic!(asset palette &layer.palette)),
            )
        })
        .collect();
    // Check if all dimensions are correct
    let initial_dimesions = layer_list[0].0.size();
    // Panic if dimensions are mismatched
    layer_list.iter().for_each(|layer| if layer.0.size() != initial_dimesions {data::global_panic!(mismatch "ModularSpriteLayer Base", initial_dimesions => layer.0.size())});
    // Define starting image
    let mut baked_image = Image::gen_image_color(
        initial_dimesions.x as u16,
        initial_dimesions.y as u16,
        BLANK.into(),
    );

    layer_list.iter().for_each(|layer| {
        let image = layer.0.get_texture_data();
        for y in 0..image.height as u32 {
            for x in 0..image.width as u32 {
                let pixel = image.get_pixel(x, y);

                // Skip transparent pixels
                if pixel.a == 0.0 {
                    continue;
                }

                // Map grayscale values to palette choices
                // Assuming templates use red channel (or brightness) to determine depth:
                let brightness = pixel.r;

                baked_image.set_pixel(
                    x,
                    y,
                    hex_to_color(layer.1.brightness_to_color(brightness).hex).into(),
                );
            }
        }
    });

    // Convert the computed image into a GPU texture ready for your render pipelines
    Texture2D::from_image(&baked_image)
}
