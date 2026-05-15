use macroquad::color::{DARKGRAY, SKYBLUE};
use macroquad::input::{is_key_down, is_key_pressed, KeyCode};
use macroquad::prelude::*;
use crate::game::Game;
use crate::game::Colors;
use crate::game::Dimensions;
use crate::game::piece::PIECE_TYPES;
use crate::strategies::RandomStrategy;

pub struct Gui {
    dimensions: Dimensions,
    game: Game,
}
impl Gui {
    pub fn window_conf() -> Conf {
        Conf {
            window_title: "Hex FRVR".to_string(),
            window_resizable: true,
            window_width: 800,
            window_height: 800,
            high_dpi: true,
            ..Default::default()
        }
    }

    pub fn new(game: Game) -> Self {
        Self {
            dimensions: Dimensions::new(screen_width(), screen_height()),
            game
        }
    }

    pub async fn run(&mut self) {
        let mut screen_dimensions = (screen_width(), screen_height());
        loop {
            let current_screen_dimensions = (screen_width(), screen_height());
            if current_screen_dimensions != screen_dimensions {
                screen_dimensions = current_screen_dimensions;
                self.dimensions = Dimensions::new(screen_dimensions.0, screen_dimensions.1);
            }

            clear_background(Colors::BG_COLOUR);
            self.draw_controls();
            self.draw_board();
            self.draw_hand();


            if !self.handle_input() { return; }

            next_frame().await;
        }
    }

    fn draw_controls(&self) {
        const TEXT_LINES: [&str; 6] = [
            "Controls:",
            "[Space] Play strategy continuously",
            "[Tab] Step strategy",
            "[Z] Cycle strategy down",
            "[X] Cycle strategy up",
            "[R] Reset",
        ];

        TEXT_LINES.iter().enumerate().for_each(|(i, line)| {
            draw_text(line, 10., 20. + 20. * i as f32, 20., WHITE);
        })
    }

    fn draw_board(&self) {
        for ((hex_cx, hex_cy), filled) in self.dimensions.board_hex_centers.iter().zip(self.game.bit_iter()) {
            let fill_color = if filled { Colors::FULL_COLOUR } else { Colors::EMPTY_COLOUR };
            self.draw_hex(*hex_cx, *hex_cy, fill_color);
        }
    }

    fn draw_hand(&self) {
        for (piece_id, (piece_cx, piece_cy)) in self.game.hand().iter().zip(self.dimensions.hand_piece_centers.iter()) {
            self.draw_piece(*piece_cx, *piece_cy, *piece_id);
        }
    }

    fn draw_piece(&self, x: f32, y: f32, piece_id: usize) {
        let piece = PIECE_TYPES[piece_id];
        let (mut centroid_x, mut centroid_y) = (0., 0.);
        for hex in piece {
            let (hex_x, hex_y) = self.dimensions.h2c(hex.0, hex.1);
            centroid_x += hex_x / 4.;
            centroid_y += hex_y / 4.;
        }

        for hex in piece {
            let (hex_x, hex_y) = self.dimensions.h2c(hex.0, hex.1);
            let offset_x = hex_x - centroid_x;
            let offset_y = hex_y - centroid_y;
            self.draw_hex(x + offset_x, y + offset_y, Colors::FULL_COLOUR);
        }
    }

    fn draw_hex(&self, x: f32, y: f32, color: Color) {
        draw_poly(x, y, 6, self.dimensions.major_radius * 0.94, 30., color);
    }

    fn handle_input(&mut self) -> bool {
        if is_key_pressed(KeyCode::Tab) {
            println!("Tab pressed!");

            let strategy = RandomStrategy{};
            match self.game.play_strategy(strategy) {
                Ok(_) => println!("Played strategy move!"),
                Err(e) => println!("Strategy error: {:?}", e),
            }
        }

        if is_key_pressed(KeyCode::Space) {
            println!("Space pressed!");
        }

        if is_key_down(KeyCode::LeftSuper) && is_key_pressed(KeyCode::W) {
            return false;
        }

        true
    }
}

