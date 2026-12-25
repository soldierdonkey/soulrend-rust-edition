use data::params::PromptParams;
use render::canvas::Canvas;
use render::color::RED;
use render::text::draw_line_of_text;

/// Draws play's line of red text at the top.
pub fn draw_prompt(canvas: &mut Canvas, text: &str, params: &PromptParams) {
    draw_line_of_text(canvas, text, params.play_x, params.y, params.size, RED);
}
