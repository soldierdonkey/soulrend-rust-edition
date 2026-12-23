use super::*;

/// Checks that places are inside the page and that an empty pixel is around
/// each. Needs no graphics device.
#[test]
fn letters_never_touch_each_other_or_the_edge() {
    let mut rows = Rows::new(64);
    let mut placed: Vec<Rect> = Vec::new();
    for (width, height) in [(7, 9), (3, 12), (20, 5), (1, 1), (30, 8)]
        .into_iter()
        .cycle()
    {
        let Some((x, y)) = rows.place(width, height) else {
            break;
        };
        let place = Rect::new(x as f32, y as f32, width as f32, height as f32);
        assert!(x >= 1 && y >= 1 && x + width < 64 && y + height < 64);
        for other in &placed {
            // `overlaps` counts touching, so this leaves a pixel between them.
            assert!(!place.overlaps(other), "{place:?} touches {other:?}");
        }
        placed.push(place);
    }
    assert!(placed.len() > 10, "only {} fit", placed.len());
}

#[test]
fn an_image_that_only_just_fits_is_placed() {
    assert_eq!(Rows::new(10).place(8, 8), Some((1, 1)));
    assert_eq!(Rows::new(10).place(9, 8), None);
    assert_eq!(Rows::new(10).place(8, 9), None);
}
