use data::params::PromptParams;
use render::canvas::Canvas;
use render::color::RED;
use render::text::draw_line_of_text;

/// Draws a red line of plain text from `x`. Line 0 is the top one.
pub fn draw_prompt(canvas: &mut Canvas, text: &str, x: f32, line: u8, params: &PromptParams) {
    let y = params.y + f32::from(line) * params.line_height;
    draw_line_of_text(canvas, text, x, y, params.size, RED);
}
