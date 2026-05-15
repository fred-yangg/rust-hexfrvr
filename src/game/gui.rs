use macroquad::color::{DARKGRAY, SKYBLUE};
use macroquad::input::{is_key_down, is_key_pressed, KeyCode};
use macroquad::prelude::*;
use crate::game::Game;
use crate::game::Colors;
use crate::game::Dimensions;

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
            self.draw_board();


            if !self.handle_input() { return; }

            next_frame().await;
        }
    }

    fn draw_board(&self) {
        for ((hex_cx, hex_cy), filled) in self.dimensions.hex_centers.iter().zip(self.game.bit_iter()) {
            let fill_color = if filled { Colors::FULL_COLOUR } else { Colors::EMPTY_COLOUR };
            draw_poly(*hex_cx, *hex_cy, 6, self.dimensions.major_radius * 0.94, 30., fill_color);
        }
    }

    fn handle_input(&mut self) -> bool {
        if is_key_pressed(KeyCode::Space) {
            println!("Space pressed!");
        }

        if is_key_down(KeyCode::LeftSuper) && is_key_pressed(KeyCode::W) {
            return false;
        }

        true
    }
}

