use data::assets;
use data::consts::LOGICAL_WIDTH;
use data::debug::debug_frame;
use data::items::ItemType;
use glam::Vec2;
use render::canvas::Canvas;
use render::rich_text::draw_rich_text;
use sim::item::Item;

use crate::runtime::Runtime;

impl Runtime {
    // Generate Tooltip is on Runtime because who the fuck knows what your gamestate is. Depends both on inputs and player data.
    pub fn generate_tooltip(&self, item: &Item) -> Vec<String> {
        let item_data = assets::items::get(&item.id)
            .unwrap_or_else(|| data::global_panic!(data items &item.id));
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
    pub fn draw_tooltip(&self, canvas: &mut Canvas, item: &Item, mouse: Vec2) {
        if let Some(item_entry) = assets::items::get(&item.id) {
            let palette = assets::palette::get(&item_entry.palette)
                .unwrap_or_else(|| data::global_panic!(data palette &item_entry.palette));
            draw_rich_text(
                canvas,
                &self.generate_tooltip(item),
                mouse.x,
                mouse.y,
                LOGICAL_WIDTH / 2.0,
                &palette.background,
                palette,
            );
        }
    }
}
