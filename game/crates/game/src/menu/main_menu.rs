use render::canvas::Canvas;

use crate::runtime::{Inputs, Runtime};

pub fn main_menu(game: &mut Runtime, canvas: &mut Canvas, inputs: &Inputs) {
    game.render_screen(canvas, "soulrend:background/main_menu".to_string(), inputs);
}
