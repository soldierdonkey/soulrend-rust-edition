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
    let grid = "SlotGrid(slots: [], columns: 1, gap: 0, sprite: None)";
    let text = |action| {
        format!(
            "TextButton(text: \"a\", slice: None, text_color: (0, 0, 0, 255), \
             font_size: 48, action: {action})"
        )
    };
    let cases = [
        (slot.to_string(), true),
        (group(&group(slot)), true),
        (grid.to_string(), true),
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

#[test]
fn a_grids_slots_share_its_size_and_leave_the_gaps() {
    let size = |size, slots, columns, gap| {
        grid_slot_size(size, slots, NonZeroU32::new(columns).unwrap(), gap)
    };
    assert_eq!(size((120.0, 540.0), 4, 1, 20.0), (120.0, 120.0));
    // The last row isn't full.
    assert_eq!(size((320.0, 210.0), 5, 3, 10.0), (100.0, 100.0));
    // None at all are measured as one row.
    assert_eq!(size((100.0, 50.0), 0, 1, 10.0), (100.0, 50.0));
}

#[test]
fn a_screens_keys_are_optional_and_count_as_its_buttons_do() {
    let screen = |keys: &str| -> UiScreenRegistryData {
        ron::from_str(&format!("(window: None, widgets: (list: []), {keys})")).unwrap()
    };
    assert!(screen("").keys.is_empty());
    let start = screen("keys: [(Space, StartInstance)]");
    assert_eq!(start.keys, [(Key::Space, UiAction::StartInstance)]);
    assert!(!start.needs_instance());
    assert!(screen("keys: [(R, SwitchItemWithMouse(Mouse))]").needs_instance());
}
