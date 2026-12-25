use data::ui::SlotBinding;
use glam::{Vec2, vec2};
use sim::item::Item;
use sim::rect::Rect;

use super::*;

const PLAY: UiAction = UiAction::CloseCurrentMenu;
const HOTBAR: SlotBinding = SlotBinding::Hotbar(0);

/// 100 pixels each way from here.
fn at(x: f32, y: f32, content: Content) -> Placed {
    Placed {
        rect: Rect::new(x, y, 100.0, 100.0),
        content,
    }
}

fn button(action: &UiAction) -> Content<'_> {
    Content::SpriteButton {
        action,
        sprite: "a:b",
    }
}

fn slot(binding: &SlotBinding, disabled: bool) -> Content<'_> {
    Content::Slot {
        binding,
        sprite: None,
        disabled,
    }
}

fn hover(mouse_position: Vec2) -> Inputs {
    Inputs {
        mouse_position,
        ..Default::default()
    }
}

fn click(mouse_position: Vec2) -> Inputs {
    Inputs {
        mouse_released: true,
        ..hover(mouse_position)
    }
}

#[test]
fn only_what_is_under_the_mouse_is_hovered_and_clicked() {
    let placed = [
        at(0.0, 0.0, button(&PLAY)),
        at(200.0, 0.0, slot(&HOTBAR, false)),
    ];
    let find = |inputs: &Inputs| interact(&placed, inputs, None);
    assert_eq!(find(&hover(vec2(150.0, 50.0))), Interaction::default());
    assert_eq!(find(&click(vec2(150.0, 50.0))), Interaction::default());

    let hovered = find(&hover(vec2(50.0, 50.0)));
    assert_eq!((hovered.hovered, hovered.actions), (vec![0], vec![]));
    assert_eq!(find(&click(vec2(50.0, 50.0))).actions, [PLAY]);
    let swap = UiAction::SwitchItemWithMouse(HOTBAR);
    assert_eq!(find(&click(vec2(250.0, 50.0))).actions, [swap]);
}

#[test]
fn what_is_behind_a_screen_takes_no_click() {
    for content in [Content::Window("a:w"), Content::Background("a:b")] {
        let placed = [at(0.0, 0.0, content)];
        let found = interact(&placed, &click(vec2(50.0, 50.0)), None);
        assert_eq!(found, Interaction::default());
    }
}

#[test]
fn a_slot_has_a_tooltip_only_with_an_item_in_it() {
    let mut inventory = Inventory::new();
    let placed = [at(0.0, 0.0, slot(&HOTBAR, false))];
    let mouse = hover(vec2(50.0, 50.0));
    assert_eq!(interact(&placed, &mouse, Some(&inventory)).actions, []);
    inventory.set_slot(&HOTBAR, Some(Item::new("test:iron_axe".to_string())));
    let actions = interact(&placed, &mouse, Some(&inventory)).actions;
    assert_eq!(actions, [UiAction::Tooltip(HOTBAR)]);
}
