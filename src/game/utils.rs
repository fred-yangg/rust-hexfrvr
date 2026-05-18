use macroquad::math::{f32, u16, Vec2};
use macroquad::color::Color;
use macroquad::prelude::{draw_text, measure_text};

pub fn draw_text_right(text: &str, x: f32, y: f32, font_size: f32, color: Color) {
    let dims = measure_text(text, None, font_size as u16, 1.0);
    draw_text(text, x - dims.width, y, font_size, color);
}

pub fn draw_text_centered(text: &str, cx: f32, cy: f32, font_size: f32, color: Color) {
    let dims = measure_text(text, None, font_size as u16, 1.0);
    draw_text(text, cx - dims.width / 2.0, cy + dims.height / 2.0, font_size, color);
}

pub fn bit_iter(bits: u64) -> impl Iterator<Item=bool> {
    (0..61)
        .map(move |i| {
            (bits >> i) & 1 == 1
        })
}

pub fn within_distance(a: Vec2, b: Vec2, distance: f32) -> bool {
    a.distance_squared(b) <= distance * distance
}