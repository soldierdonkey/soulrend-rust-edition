use data::assets;
use data::ui::SlotBinding;
use sim::rect::Rect;

use super::*;
use crate::menu::layout::Content;

/// By the numbers in its file.
#[test]
fn the_nine_slots_are_in_a_row_near_the_bottom_and_can_be_marked() {
    assets::init();
    let placed = layout(screen(HOTBAR), Vec2::ZERO);
    assert_eq!(placed.len(), Inventory::new().hotbar.len());
    for (index, placed) in placed.iter().enumerate() {
        let x = 480.0 + 108.0 * index as f32;
        assert_eq!(placed.rect, Rect::new(x, 972.0, 96.0, 96.0));
        let Content::Slot {
            binding,
            picked: Some(_),
            ..
        } = placed.content
        else {
            panic!("{placed:?}");
        };
        assert_eq!(*binding, SlotBinding::Hotbar(index));
    }
}
