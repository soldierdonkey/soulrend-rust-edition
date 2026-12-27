//! The bars of play: the player's `hp`, and their stamina under it
//! (docs/spec/menus.md#the-bars-in-play).

#[cfg(test)]
mod tests;

use data::params::BarParams;
use render::canvas::Canvas;
use render::color::Color;
use sim::creature::Creature;
use sim::rect::Rect;

const HP: Color = Color::from_rgba(200, 40, 48, 255);
const STAMINA: Color = Color::from_rgba(72, 176, 80, 255);
const BACK: Color = Color::from_rgba(0, 0, 0, 160);
/// How far the back of a bar reaches out around it, in canvas pixels.
const EDGE: f32 = 4.0;

/// `refused` is how many ticks ago a press found no stamina left, if one did.
pub fn draw_bars(
    canvas: &mut Canvas,
    creature: &Creature,
    refused: Option<u32>,
    params: &BarParams,
) {
    let [hp, stamina] = places(params);
    draw_bar(canvas, hp, share(creature.hp, creature.max_hp), HP);
    let left = share(creature.stamina, creature.max_stamina);
    draw_bar(canvas, stamina, left, STAMINA);
    let light = refused.map_or(0.0, |ticks| light(ticks, params.flash));
    if light > 0.0 {
        let alpha = (light * 255.0).round() as u8;
        canvas.rect(stamina, Color::from_rgba(255, 255, 255, alpha));
    }
}

/// Where each is when it is full.
fn places(params: &BarParams) -> [Rect; 2] {
    let under = params.height + params.gap;
    [params.y, params.y + under].map(|y| Rect::new(params.x, y, params.width, params.height))
}

fn draw_bar(canvas: &mut Canvas, full: Rect, share: f32, color: Color) {
    let back = Rect::new(
        full.x - EDGE,
        full.y - EDGE,
        full.w + 2.0 * EDGE,
        full.h + 2.0 * EDGE,
    );
    canvas.rect(back, BACK);
    canvas.rect(Rect::new(full.x, full.y, full.w * share, full.h), color);
}

/// How full a bar is, from 0 to 1.
fn share(left: f32, most: f32) -> f32 {
    if most > 0.0 {
        (left / most).clamp(0.0, 1.0)
    } else {
        0.0
    }
}

/// How brightly the bar is lit so many ticks after the press: it fades over `flash` ticks.
fn light(ticks: u32, flash: u32) -> f32 {
    if ticks < flash {
        1.0 - ticks as f32 / flash as f32
    } else {
        0.0
    }
}
