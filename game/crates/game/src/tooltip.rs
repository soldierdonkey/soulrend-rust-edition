use data::assets;
use data::debug::debug_frame;
use data::items::ItemType;
use data::params::Params;
use glam::Vec2;
use render::canvas::Canvas;
use render::rich_text::draw_rich_text;
use sim::item::Item;

/// The tooltip's lines, as rich text.
fn generate_tooltip(item: &Item) -> Vec<String> {
    let item_data =
        assets::items::get(&item.id).unwrap_or_else(|| data::global_panic!(data items &item.id));
    let palette = assets::palette::get(&item_data.palette)
        .unwrap_or_else(|| data::global_panic!(data items &item_data.palette));
    let mut output: Vec<String> = Vec::new();
    // TITLE
    output.push(format!(
        "§centered§§color:{}§{}",
        palette.brightness_to_level(0.55),
        item_data.name
    )); // Get main color
    output.push(format!("§hr:{}§", palette.brightness_to_level(0.0))); // Slight overhead here, pretty much just want lowest level (might change in the future)
    // Data
    match &item_data.item_type {
        ItemType::Weapon(weapon_type) => {
            output.push(format!("Weight: {}", weapon_type.weight_index));
        }
        ItemType::Armor(_armor_type) => {}
        ItemType::Material => {}
    }
    // Return
    if debug_frame() {
        println!(
            "▶ Dumping item tooltip for item: [{}] =>\n {:#?}",
            item.id, output
        )
    }
    output
}

pub fn draw_tooltip(canvas: &mut Canvas, item: &Item, mouse: Vec2, params: &Params) {
    if let Some(item_entry) = assets::items::get(&item.id) {
        let palette = assets::palette::get(&item_entry.palette)
            .unwrap_or_else(|| data::global_panic!(data palette &item_entry.palette));
        draw_rich_text(
            canvas,
            &generate_tooltip(item),
            mouse,
            params.tooltip.max_width,
            &palette.background,
            palette,
            &params.text,
        );
    }
}
