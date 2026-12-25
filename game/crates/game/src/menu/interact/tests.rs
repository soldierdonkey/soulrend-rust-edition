use data::ui::SlotBinding;
use glam::{Vec2, vec2};
use sim::rect::Rect;

use super::*;
use crate::menu::layout::layout;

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
        picked: None,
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
        mouse_released: Some(mouse_position),
        ..hover(mouse_position)
    }
}

#[test]
fn only_what_is_under_the_mouse_is_hovered_and_clicked() {
    let placed = [
        at(0.0, 0.0, button(&PLAY)),
        at(200.0, 0.0, slot(&HOTBAR, false)),
    ];
    let find = |inputs: &Inputs| interact(&placed, inputs);
    assert_eq!(find(&hover(vec2(150.0, 50.0))), Interaction::default());
    assert_eq!(find(&click(vec2(150.0, 50.0))), Interaction::default());

    let hovered = find(&hover(vec2(50.0, 50.0)));
    assert_eq!((hovered.hovered, hovered.action), (Some(0), None));
    assert_eq!(find(&click(vec2(50.0, 50.0))).action, Some(PLAY));
    let swap = UiAction::SwitchItemWithMouse(HOTBAR);
    assert_eq!(find(&click(vec2(250.0, 50.0))).action, Some(swap));
}

#[test]
fn text_and_what_is_behind_a_screen_take_no_click() {
    let label = Content::Label {
        text: "a",
        text_color: [255; 4],
        font_size: 8.0,
    };
    for content in [Content::Window("a:w"), Content::Background("a:b"), label] {
        let placed = [at(0.0, 0.0, content)];
        let found = interact(&placed, &click(vec2(50.0, 50.0)));
        assert_eq!(found, Interaction::default());
    }
}

/// Where two widgets overlap, only the one on top is hovered and clicked.
#[test]
fn the_topmost_widget_takes_the_click() {
    let (below, above) = (UiAction::OpenMenu("a:b".to_string()), PLAY);
    let placed = [at(0.0, 0.0, button(&below)), at(50.0, 0.0, button(&above))];
    for (x, index, action) in [(25.0, 0, &below), (75.0, 1, &above), (125.0, 1, &above)] {
        let found = interact(&placed, &click(vec2(x, 50.0)));
        assert_eq!(found.hovered, Some(index), "{x}");
        assert_eq!(found.action.as_ref(), Some(action), "{x}");
    }
}

/// The item that the mouse holds is drawn over the slots, wherever it is.
#[test]
fn a_disabled_slot_is_not_in_the_way() {
    let held = SlotBinding::Mouse;
    let placed = [
        at(0.0, 0.0, slot(&HOTBAR, false)),
        at(0.0, 0.0, slot(&held, true)),
    ];
    let found = interact(&placed, &click(vec2(50.0, 50.0)));
    assert_eq!(found.hovered, Some(0));
    assert_eq!(found.action, Some(UiAction::SwitchItemWithMouse(HOTBAR)));
    // Alone, it is nothing to click.
    let found = interact(&placed[1..], &click(vec2(50.0, 50.0)));
    assert_eq!(found, Interaction::default());
}

/// From a file, so that the group is flattened as a real one is. Its background
/// covers the canvas, and takes nothing from the button below it.
#[test]
fn a_widget_in_a_group_is_above_what_comes_before_the_group() {
    let button = |action: &str| {
        format!(
            "(position: Coordinates(0, 0), size: (100, 100), \
             kind: SpriteButton(sprite: \"a:b\", action: {action}))"
        )
    };
    let group = |x: u32| {
        let inner = button("CloseCurrentMenu");
        format!(
            "(position: Coordinates({x}, 0), size: (1, 1), kind: Group(\
             widgets: (list: [{inner}]), background_type: Background(\"a:b\")))"
        )
    };
    let below = button("OpenMenu(\"a:b\")");
    let clicked = |x: u32| {
        let text = format!("(window: None, widgets: (list: [{below}, {}]))", group(x));
        let screen = ron::from_str(&text).unwrap();
        let middle = vec2(960.0, 540.0);
        interact(&layout(&screen, middle), &click(middle)).action
    };
    assert_eq!(clicked(0), Some(UiAction::CloseCurrentMenu));
    assert_eq!(clicked(500), Some(UiAction::OpenMenu("a:b".to_string())));
}

/// Two buttons side by side, and nothing at 250.
#[test]
fn a_click_is_a_press_and_a_release_on_one_widget() {
    let other = UiAction::OpenMenu("a:b".to_string());
    let placed = [at(0.0, 0.0, button(&PLAY)), at(100.0, 0.0, button(&other))];
    // (where the press began, where the mouse is now, whether that counts)
    let cases = [
        (50.0, 50.0, true),
        // Elsewhere on it, or dragged off it and back: only the ends count.
        (10.0, 90.0, true),
        (50.0, 150.0, false),
        (50.0, 250.0, false),
        (250.0, 50.0, false),
        (250.0, 250.0, false),
    ];
    for (began, now, counts) in cases {
        let (began, now) = (Some(vec2(began, 50.0)), vec2(now, 50.0));
        let held = Inputs {
            mouse_down: began,
            ..hover(now)
        };
        let let_go = Inputs {
            mouse_released: began,
            ..hover(now)
        };
        let held = interact(&placed, &held);
        assert_eq!((held.pressed, held.action), (counts, None), "{began:?}");
        let let_go = interact(&placed, &let_go);
        assert!(!let_go.pressed);
        assert_eq!(let_go.action.is_some(), counts, "{began:?}");
        assert_eq!(held.hovered, let_go.hovered);
    }
}
