use crate::runtime::Runtime;

pub fn main_menu(game: &mut Runtime) {
    game.render_screen("soulrend:background/main_menu".to_string());
}
