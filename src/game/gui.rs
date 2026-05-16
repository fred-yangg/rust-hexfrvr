use itertools::izip;
use macroquad::input::{is_key_down, is_key_pressed, KeyCode};
use macroquad::prelude::*;
use crate::game::{Game, Strategy, Colors, Dimensions, draw_text_right, PIECE_TYPES, bit_iter, Placement, draw_text_centered};
use crate::strategies::{checks, RANDOM, VOID_COHESION_D1, VOID_COHESION_D2, VOID_COHESION_D3};

#[derive(Copy, Clone)]
enum HexState {
    Empty,
    Full,
    Cleared,
    Placed,
    PlacedCleared,
}

pub struct Gui {
    dimensions: Dimensions,
    game: Game,
    selected_strategy: usize,
    playing_continuously: bool,
    game_over: bool,
    hex_states: Vec<HexState>,
}
impl Gui {
    const STRATEGIES: [&Strategy; 4] = [
        &RANDOM,
        &VOID_COHESION_D1,
        &VOID_COHESION_D2,
        &VOID_COHESION_D3,
    ];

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
            game,
            selected_strategy: 0,
            game_over: false,
            playing_continuously: false,
            hex_states: vec![HexState::Empty; 61],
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
            self.draw_text();
            self.draw_board();
            self.draw_hand();


            if !self.handle_input() { return; }
            if self.playing_continuously {
                self.play_selected_strategy();
            }

            next_frame().await;
        }
    }

    fn draw_text(&self) {
        const LEFT_TEXT_LINES: [&str; 5] = [
            "[Space] Toggle auto-play",
            "[Tab] Play strategy",
            "[Z] Cycle strategy down",
            "[X] Cycle strategy up",
            "[R] Reset",
        ];

        LEFT_TEXT_LINES.iter().enumerate().for_each(|(i, line)| {
            draw_text(line, 10., 20. + 20. * i as f32, 20., Colors::TEXT_COLOUR);
        });

        let right_text_lines = [
            format!("Selected strategy: {}", Self::STRATEGIES[self.selected_strategy].name),
            format!("Moves played: {}", self.game.move_count()),
        ];

        right_text_lines.iter().enumerate().for_each(|(i, line)| {
            draw_text_right(line, screen_width() - 10., 20. + 20. * i as f32, 20., Colors::TEXT_COLOUR);
        });

        if self.game_over {
            draw_text_centered("Game Over!", screen_width() / 2., 30., 40., Colors::ERROR_COLOUR);
        }
    }

    fn draw_board(&self) {
        for ((hex_cx, hex_cy), hex_state) in self.dimensions.board_hex_centers.iter().zip(self.hex_states.iter()) {
            let fill_color = match hex_state {
                HexState::Empty => Colors::EMPTY_COLOUR,
                HexState::Full => Colors::FULL_COLOUR,
                HexState::Cleared => Colors::CLEARED_COLOUR,
                HexState::Placed => Colors::PLACED_COLOUR,
                HexState::PlacedCleared => Colors::PLACED_CLEARED_COLOUR,
            };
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
        if is_key_down(KeyCode::LeftSuper) && is_key_pressed(KeyCode::W) {
            return false;
        }

        if is_key_pressed(KeyCode::Z) {
            println!("Z pressed!");
            self.cycle_strategy(-1);
        }

        if is_key_pressed(KeyCode::X) {
            println!("X pressed!");
            self.cycle_strategy(1);
        }

        if is_key_pressed(KeyCode::Tab) && !self.playing_continuously {
            println!("Tab pressed!");
            self.play_selected_strategy();
        }

        if is_key_pressed(KeyCode::Space) {
            println!("Space pressed!");
            self.toggle_continuous_play();
        }

        if is_key_pressed(KeyCode::R) {
            println!("R pressed!");
            println!("Checks size: {}", checks().len());
            self.reset_game();
        }

        true
    }

    fn play_selected_strategy(&mut self) {
        let strategy = Self::STRATEGIES[self.selected_strategy];
        let old_board = self.game.board();
        match self.game.play_strategy(strategy) {
            Err(_) => self.game_over = true,
            Ok(placement) => self.update_hex_states(old_board, placement),
        }
    }

    fn update_hex_states(&mut self, old_board: u64, placement: Placement) {
        self.hex_states = izip![bit_iter(old_board), bit_iter(self.game.board()), bit_iter(placement)]
            .map(|state| {
                match state {
                    (_, true, true) => HexState::Placed,
                    (_, false, true) => HexState::PlacedCleared,
                    (false, _, false) => HexState::Empty,
                    (true, true, false) => HexState::Full,
                    (true, false, false) => HexState::Cleared,
                }
            })
            .collect();
    }

    fn toggle_continuous_play(&mut self) {
        self.playing_continuously = !self.playing_continuously;
    }

    fn reset_game(&mut self) {
        self.game = Game::new();
        self.playing_continuously = false;
        self.game_over = false;
        self.hex_states = vec![HexState::Empty; 61];
    }

    fn cycle_strategy(&mut self, direction: i32) {
        self.selected_strategy = (self.selected_strategy as i32 + direction).rem_euclid(Self::STRATEGIES.len() as i32) as usize;
    }
}

