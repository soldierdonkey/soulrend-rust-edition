use crate::runtime::{Inputs, Runtime};

pub fn main_menu(game: &mut Runtime, inputs: &Inputs) {
    game.render_screen("soulrend:background/main_menu".to_string(), inputs);
}
