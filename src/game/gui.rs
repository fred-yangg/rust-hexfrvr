use itertools::izip;
use macroquad::input::{is_key_down, is_key_pressed, KeyCode};
use macroquad::prelude::*;
use crate::game::{Game, Colors, Dimensions, draw_text_right, PIECE_TYPES, bit_iter, Placement, draw_text_centered, within_distance, Piece, POSITIONS, Position, GameError};
use crate::strategies::{STRATEGIES};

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
    dragged_piece_index: Option<usize>,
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
            game,
            selected_strategy: 0,
            game_over: false,
            playing_continuously: false,
            hex_states: vec![HexState::Empty; 61],
            dragged_piece_index: None,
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

            self.handle_pointer();
            if !self.handle_keyboard() { return; }
            if self.playing_continuously {
                self.play_selected_strategy();
            }

            next_frame().await;
        }
    }

    fn draw_text(&self) {
        const LEFT_TEXT_LINES: [&str; 6] = [
            "[Drag & Drop] Place piece",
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
            format!("Selected strategy: {}", STRATEGIES[self.selected_strategy].name),
            format!("Moves played: {}", self.game.move_count()),
            format!("Auto-play: {}", if self.playing_continuously { "ON" } else { "OFF" }),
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
        for (i, (piece_id, (piece_cx, piece_cy))) in self.game.hand().iter().zip(self.dimensions.hand_piece_centers.iter()).enumerate() {
            if let Some(dragged_piece_index) = self.dragged_piece_index && dragged_piece_index == i {
                let mouse_position = mouse_position();
                self.draw_piece(mouse_position.0, mouse_position.1, *piece_id);
            } else {
                self.draw_piece(*piece_cx, *piece_cy, *piece_id);
            }
        }
    }

    fn draw_piece(&self, x: f32, y: f32, piece_id: usize) {
        let piece = PIECE_TYPES[piece_id];
        let (centroid_x, centroid_y) = self.piece_centroid(piece);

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

    fn piece_centroid(&self, piece: Piece) -> (f32, f32) {
        let (mut centroid_x, mut centroid_y) = (0., 0.);
        for hex in piece {
            let (hex_x, hex_y) = self.dimensions.h2c(hex.0, hex.1);
            centroid_x += hex_x / 4.;
            centroid_y += hex_y / 4.;
        }
        (centroid_x, centroid_y)
    }

    fn handle_keyboard(&mut self) -> bool {
        if is_key_down(KeyCode::LeftSuper) && is_key_pressed(KeyCode::W) {
            return false;
        }

        if is_key_pressed(KeyCode::Z) {
            self.cycle_strategy(-1);
        }

        if is_key_pressed(KeyCode::X) {
            self.cycle_strategy(1);
        }

        if is_key_pressed(KeyCode::Tab) {
            self.playing_continuously = false;
            self.play_selected_strategy();
        }

        if is_key_pressed(KeyCode::Space) {
            self.toggle_continuous_play();
        }

        if is_key_pressed(KeyCode::R) {
            self.reset_game();
        }

        true
    }

    fn handle_pointer(&mut self) {
        if is_mouse_button_pressed(MouseButton::Left) {
            let mouse_pos = mouse_position();
            match self.hittest_hand_piece(Vec2::new(mouse_pos.0, mouse_pos.1)) {
                None => (),
                Some(piece_index) => {
                    self.dragged_piece_index = Some(piece_index);
                    self.playing_continuously = false;
                }
            }
        }

        if is_mouse_button_released(MouseButton::Left) && let Some(dragged_piece_index) = self.dragged_piece_index {
            let piece_corner = self.dragged_piece_corner(dragged_piece_index);
            match self.hittest_board_hex(piece_corner) {
                None => (),
                Some(position) => self.attempt_pointer_move(dragged_piece_index, position)
            }
            self.dragged_piece_index = None;
        }
    }

    fn hittest_hand_piece(&self, target: Vec2) -> Option<usize> {
        for (i, (piece_cx, piece_cy)) in self.dimensions.hand_piece_centers.iter().enumerate() {
            if within_distance(target, Vec2::new(*piece_cx, *piece_cy), self.dimensions.major_radius * 4.) {
                return Some(i);
            }
        }
        None
    }

    fn hittest_board_hex(&self, target: Vec2) -> Option<Position> {
        for (i, (hex_cx, hex_cy)) in self.dimensions.board_hex_centers.into_iter().enumerate() {
            if within_distance(target, Vec2::new(hex_cx, hex_cy), self.dimensions.minor_radius) {
                let position = POSITIONS[i];
                return Some(position);
            }
        }
        None
    }

    fn attempt_pointer_move(&mut self, dragged_piece_index: usize, position: Position) {
        let old_board = self.game.board();
        match self.game.attempt_move(dragged_piece_index, position) {
            Ok(placement) => self.update_hex_states(old_board, placement),
            Err(GameError::InvalidMove | GameError::OutOfMoves(None)) => (),
            Err(GameError::OutOfMoves(Some(placement))) => {
                self.update_hex_states(old_board, placement);
                self.game_over = true;
            },
        }
    }

    fn dragged_piece_corner(&mut self, dragged_piece_index: usize) -> Vec2 {
        let mouse_pos = mouse_position();
        let piece_id = self.game.hand()[dragged_piece_index];
        let piece = PIECE_TYPES[piece_id];
        let piece_centroid = self.piece_centroid(piece);
        Vec2::new(mouse_pos.0, mouse_pos.1) - Vec2::new(piece_centroid.0, piece_centroid.1)
    }

    fn play_selected_strategy(&mut self) {
        let strategy = STRATEGIES[self.selected_strategy];
        let old_board = self.game.board();
        match self.game.play_strategy(&strategy) {
            Err(_) => {
                self.game_over = true;
                self.playing_continuously = false;
            },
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
        self.selected_strategy = (self.selected_strategy as i32 + direction).rem_euclid(STRATEGIES.len() as i32) as usize;
    }
}

