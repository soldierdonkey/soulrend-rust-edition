use super::*;

/// A screen with one widget of this kind.
fn needs_instance(kind: &str) -> bool {
    let screen = format!(
        "(window: None, widgets: (list: [(position: Center, size: (1, 1), kind: {kind})]))"
    );
    let screen: UiScreenRegistryData = ron::from_str(&screen).unwrap();
    screen.needs_instance()
}

fn button(action: &str) -> String {
    format!("SpriteButton(sprite: \"a:b\", action: {action})")
}

fn group(kind: &str) -> String {
    format!(
        "Group(background_type: None, \
         widgets: (list: [(position: Center, size: (1, 1), kind: {kind})]))"
    )
}

#[test]
fn a_screen_needs_an_instance_if_a_widget_uses_the_inventory() {
    let slot = "InventorySlot(binding: Hotbar(0), sprite: None, disabled: None)";
    let text = |action| {
        format!(
            "TextButton(text: \"a\", slice: None, text_color: (0, 0, 0, 255), \
             font_size: 48, action: {action})"
        )
    };
    let cases = [
        (slot.to_string(), true),
        (group(&group(slot)), true),
        (button("SwitchItemWithMouse(Mouse)"), true),
        (text("SwitchItemWithMouse(Mouse)"), true),
        (text("CloseCurrentMenu"), false),
        (group(&button("EnterInstanceManager")), false),
        (button("OpenMenu(\"a:b\")"), false),
    ];
    for (kind, expected) in cases {
        assert_eq!(needs_instance(&kind), expected, "{kind}");
    }
}
