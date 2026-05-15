use macroquad::math::{f32, i32};
use crate::game::piece::POSITIONS;

pub struct Dimensions {
    pub major_radius: f32,
    pub minor_radius: f32,
    pub board_hex_centers: [(f32, f32); 61],
    pub hand_piece_centers: [(f32, f32); 3],
}

impl Dimensions {
    pub fn new(width: f32, height: f32) -> Self {
        let min_dim = width.min(height);
        let major_radius = min_dim / 26.0;
        let minor_radius = major_radius * 30_f32.to_radians().cos();
        let board_center_x = width / 2.0;
        let board_center_y = height / 2.0 - 4.0 * major_radius;
        let piece_center_y = board_center_y + 12.0 * major_radius;

        let mut dimensions = Self {
            major_radius,
            minor_radius,
            board_hex_centers: [(0., 0.);61],
            hand_piece_centers: [
                (board_center_x - min_dim / 3., piece_center_y),
                (board_center_x, piece_center_y),
                (board_center_x + min_dim / 3., piece_center_y),
            ],
        };

        for (i, position) in POSITIONS.iter().enumerate() {
            let (offset_x, offset_y) = dimensions.h2c(position.0 - 4, position.1 - 4);
            dimensions.board_hex_centers[i] = (board_center_x + offset_x, board_center_y + offset_y);
        }

        dimensions
    }

    // hex index to cartesian
    pub fn h2c(&self, row: i32, col: i32) -> (f32, f32) {
        let (row, col) = (row as f32, col as f32);
        let x = (2.0 * col - row) * self.minor_radius;
        let y = 1.5 * row * self.major_radius;
        (x, y)
    }
}