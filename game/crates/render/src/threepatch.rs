use std::f32::consts::{FRAC_PI_2, PI};

use data::assets;
use data::debug::debug_frame;
use glam::vec2;
use sim::rect::Rect;

use crate::canvas::{Canvas, SpriteParams};
use crate::sprites;

#[cfg(test)]
pub(crate) mod tests;

pub fn draw_3_patch_window(canvas: &mut Canvas, id: &str, dest_rect: Rect) {
    let corner_key = format!("{}/corner", id);
    let side_key = format!("{}/side", id);
    let center_key = format!("{}/center", id);
    let (corner, side, center) = if let (Some(c_tex), Some(s_tex), Some(ctr_tex)) = (
        sprites::get(&corner_key),
        sprites::get(&side_key),
        sprites::get(&center_key),
    ) {
        (c_tex, s_tex, ctr_tex)
    } else {
        panic!(
            "Error! Any one of Sprites: {}, {}, {} is not in the Sprite Registry!",
            &corner_key, &side_key, &center_key
        );
    };
    let x = dest_rect.x;
    let y = dest_rect.y;
    let w = dest_rect.w;
    let h = dest_rect.h;

    // Apply the scaling factor to the raw texture dimensions
    let (c_size, s_thick) = if let Some(size) = assets::threepatch::get(id) {
        (size.border_size, size.border_size)
    } else {
        (corner.width(), side.height())
    };

    // The inner fill area shrinks because the borders take up more space
    let dynamic_w = w - (c_size * 2.0);
    let dynamic_h = h - (c_size * 2.0);

    if debug_frame() {
        println!("--- 3-Patch Scaled Telemetry ---");
        println!(
            "Scaled Corner Size: {}, Scaled Side Thickness: {}",
            c_size, s_thick
        );
        println!("Dynamic Fill Workspace: {}x{}", dynamic_w, dynamic_h);
    }

    // =========================================================================
    // 1. DRAW THE CENTER
    // =========================================================================
    if dynamic_w > 0.0 && dynamic_h > 0.0 {
        canvas.sprite(
            center,
            Rect::new(x + c_size, y + c_size, dynamic_w, dynamic_h),
            SpriteParams::default(),
        );
    }

    // =========================================================================
    // 2. DRAW THE CORNERS (Using scaled dest_size)
    // =========================================================================

    // Top-Left (0°)
    canvas.sprite(
        corner,
        Rect::new(x, y, c_size, c_size),
        SpriteParams::default(),
    );

    // Top-Right (90°)
    canvas.sprite(
        corner,
        Rect::new(x + w, y, c_size, c_size),
        turned(FRAC_PI_2, x + w, y),
    );

    // Bottom-Right (180°)
    canvas.sprite(
        corner,
        Rect::new(x + w, y + h, c_size, c_size),
        turned(PI, x + w, y + h),
    );

    // Bottom-Left (270°)
    canvas.sprite(
        corner,
        Rect::new(x, y + h, c_size, c_size),
        turned(FRAC_PI_2 * 3.0, x, y + h),
    );

    // =========================================================================
    // 3. DRAW THE SIDES (Using scaled side thicknesses)
    // =========================================================================
    if dynamic_w > 0.0 {
        // Top Side (0°)
        canvas.sprite(
            side,
            Rect::new(x + c_size, y, dynamic_w, s_thick),
            SpriteParams::default(),
        );

        // Bottom Side (180°)
        let b_x = x + w - c_size;
        let b_y = y + h;
        canvas.sprite(
            side,
            Rect::new(b_x, b_y, dynamic_w, s_thick),
            turned(PI, b_x, b_y),
        );
    }

    if dynamic_h > 0.0 {
        // Right Side (90°)
        let r_x = x + w;
        let r_y = y + c_size;
        canvas.sprite(
            side,
            Rect::new(r_x, r_y, dynamic_h, s_thick),
            turned(FRAC_PI_2, r_x, r_y),
        );

        // Left Side (270°)
        let l_x = x;
        let l_y = y + h - c_size;
        canvas.sprite(
            side,
            Rect::new(l_x, l_y, dynamic_h, s_thick),
            turned(FRAC_PI_2 * 3.0, l_x, l_y),
        );
    }
}

/// Turned clockwise about a point on the canvas.
fn turned(rotation: f32, x: f32, y: f32) -> SpriteParams {
    SpriteParams {
        rotation,
        pivot: vec2(x, y),
        ..Default::default()
    }
}
