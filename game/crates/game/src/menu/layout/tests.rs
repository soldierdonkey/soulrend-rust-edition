use super::*;

/// A screen from the text of its window and its widgets.
fn screen(window: &str, widgets: &str) -> UiScreenRegistryData {
    let text = format!("#![enable(implicit_some)](window: {window}, widgets: (list: [{widgets}]))");
    ron::from_str(&text).unwrap()
}

fn slot(position: &str, size: &str) -> String {
    format!(
        "(position: {position}, size: {size}, \
         kind: InventorySlot(binding: Mouse, sprite: None, disabled: None))"
    )
}

const MOUSE: Vec2 = vec2(100.0, 200.0);

fn rects(screen: &UiScreenRegistryData) -> Vec<Rect> {
    let placed = layout(screen, MOUSE);
    placed.iter().map(|placed| placed.rect).collect()
}

#[test]
fn a_widget_is_placed_from_the_middle_of_its_window() {
    let window = "Ui((sprite: \"a:w\", centering: Coordinates(-100, 50), w: 400, h: 200))";
    let widget = slot("Coordinates(10, -20)", "(40, 60)");
    // The window's middle is at 860,590.
    let expected = [
        Rect::new(660.0, 490.0, 400.0, 200.0),
        Rect::new(850.0, 540.0, 40.0, 60.0),
    ];
    assert_eq!(rects(&screen(window, &widget)), expected);
}

#[test]
fn a_background_covers_the_canvas_and_no_window_draws_nothing() {
    let widget = slot("Coordinates(0, 0)", "(20, 20)");
    let in_the_middle = Rect::new(950.0, 530.0, 20.0, 20.0);
    let canvas = Rect::new(0.0, 0.0, 1920.0, 1080.0);
    let background = screen("Background(\"a:b\")", &widget);
    assert_eq!(rects(&background), [canvas, in_the_middle]);
    assert_eq!(rects(&screen("None", &widget)), [in_the_middle]);
}

#[test]
fn a_mouse_widget_is_centred_on_the_mouse() {
    let screen = screen("None", &slot("Mouse", "(40, 60)"));
    assert_eq!(rects(&screen), [Rect::new(80.0, 170.0, 40.0, 60.0)]);
}

/// A group's background is a window of its own, and its widgets are drawn before
/// what comes after the group.
#[test]
fn groups_are_flattened_in_drawing_order() {
    let inner = slot("Coordinates(5, 5)", "(10, 10)");
    let group = |widgets: &str, background: &str| {
        format!(
            "(position: Coordinates(100, 0), size: (50, 50), kind: Group(\
             widgets: (list: [{widgets}]), background_type: {background}))"
        )
    };
    let nested = group(&group(&inner, "None"), "Background(\"a:b\")");
    let last = slot("Coordinates(0, 0)", "(2, 2)");
    let screen = screen("None", &format!("{nested}, {last}"));
    let expected = [
        Rect::new(0.0, 0.0, 1920.0, 1080.0),
        Rect::new(1160.0, 540.0, 10.0, 10.0),
        Rect::new(959.0, 539.0, 2.0, 2.0),
    ];
    assert_eq!(rects(&screen), expected);
}

#[test]
fn center_is_the_middle_of_what_a_widget_is_in() {
    let slot = slot("Center", "(20, 20)");
    let group = format!(
        "(position: Coordinates(30, 40), size: (50, 50), kind: Group(\
         widgets: (list: [{slot}]), background_type: None))"
    );
    let window = "Ui((sprite: \"a:w\", centering: Coordinates(100, 0), w: 200, h: 200))";
    let placed = rects(&screen(window, &format!("{slot}, {group}")));
    assert_eq!(placed[1], Rect::new(1050.0, 530.0, 20.0, 20.0));
    assert_eq!(placed[2], Rect::new(1080.0, 570.0, 20.0, 20.0));
}

/// Five slots in rows of three, each with what the grid gives them all.
#[test]
fn a_grid_is_filled_row_by_row() {
    let grid = "(position: Center, size: (320, 210), kind: SlotGrid(\
                slots: [Hotbar(0), Hotbar(1), Hotbar(2), Hotbar(3), Mouse], \
                columns: 3, gap: 10, sprite: \"a:s\", picked: \"a:p\"))";
    let screen = screen("None", grid);
    let placed = layout(&screen, MOUSE);
    let slots = placed.iter().map(|placed| {
        let Content::Slot {
            binding,
            sprite: Some("a:s"),
            picked: Some("a:p"),
            disabled: false,
        } = placed.content
        else {
            panic!("{placed:?}");
        };
        assert_eq!((placed.rect.w, placed.rect.h), (100.0, 100.0));
        (placed.rect.x, placed.rect.y, binding)
    });
    let expected = [
        (800.0, 435.0, &SlotBinding::Hotbar(0)),
        (910.0, 435.0, &SlotBinding::Hotbar(1)),
        (1020.0, 435.0, &SlotBinding::Hotbar(2)),
        (800.0, 545.0, &SlotBinding::Hotbar(3)),
        (910.0, 545.0, &SlotBinding::Mouse),
    ];
    assert!(slots.eq(expected));
}
