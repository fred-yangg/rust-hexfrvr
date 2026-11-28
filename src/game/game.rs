use macroquad::rand::ChooseRandom;
use crate::game::{Placement, Strategy, in_bounds_moves_by_piece, line_clear_checks_by_move, PIECE_BAG, Position, placement_by_piece_and_position};

#[derive(Debug)]
pub enum GameError {
    OutOfMoves(Option<Placement>),
    InvalidMove,
}

#[derive(Clone)]
pub struct Game {
    board: u64,
    hand: Vec<usize>,
    move_count: usize,
}

impl Game {
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn from_observation(board: u64, hand: [usize; 3]) -> Self {
        Self { board, hand: hand.to_vec(), move_count: 0 }
    }

    pub fn new() -> Self {
        Self {
            board: 0b000_00000_000000_0000000_00000000_000000000_00000000_0000000_000000_00000,
            hand: PIECE_BAG.choose_multiple(3).copied().collect(),
            move_count: 0,
        }
    }

    pub fn play_strategy(&mut self, strategy: &Strategy) -> Result<Placement, GameError> {
        let (piece_id, placement) = (strategy.next_move)(self)?;
        self.play_move(piece_id, placement, None);
        Ok(placement)
    }

    pub fn attempt_move(&mut self, piece_index: usize, position: Position) -> Result<Placement, GameError> {
        let piece_id = self.hand[piece_index];
        let Some(placement) = placement_by_piece_and_position().get(&(piece_id, position)) else {
            return Err(GameError::InvalidMove);
        };

        if !self.check_move_playable(*placement) {
            return Err(GameError::InvalidMove);
        }

        self.play_move(piece_id, *placement, Some(piece_index));

        if self.all_playable_moves().is_empty() {
            Err(GameError::OutOfMoves(Some(*placement)))
        } else {
            Ok(*placement)
        }
    }

    pub fn all_playable_moves(&self) -> Vec<(usize,Placement)> {
        let mut all_playable_moves = vec![];
        for piece_id in &self.hand {
            let playable_moves = in_bounds_moves_by_piece()[piece_id]
                .iter()
                .filter_map(|placement| {
                    if self.check_move_playable(*placement) {
                        Some((*piece_id, *placement))
                    } else {
                        None
                    }
                });

            all_playable_moves.extend(playable_moves);
        }

        all_playable_moves
    }

    fn check_move_playable(&self, placement: Placement) -> bool {
        (self.board & placement) == 0
    }

    fn play_move(&mut self, piece_id: usize, placement: Placement, index_hint: Option<usize>) {
        self.board |= placement;
        self.move_count += 1;
        self.perform_line_clears(placement);


        if let Some(index_hint) = index_hint && self.hand[index_hint] == piece_id {
            self.hand[index_hint] = *PIECE_BAG.choose().unwrap();
        } else if let Some(played_piece_id) = self.hand.iter_mut().find(|x| **x == piece_id) {
            *played_piece_id = *PIECE_BAG.choose().unwrap();
        }
    }

    pub fn forecast_move(&self, piece_id: usize, placement: Placement) -> Self {
        let mut lookahead = self.clone();
        lookahead.board |= placement;
        lookahead.perform_line_clears(placement);
        if let Some(played_piece_index) = self.hand.iter().position(|x| *x == piece_id) {
            lookahead.hand.remove(played_piece_index);
        }
        lookahead
    }

    fn perform_line_clears(&mut self, placement: Placement) {
        let mut to_clear = 0;

        for line in &line_clear_checks_by_move()[&placement] {
            if self.board & *line == *line {
                to_clear |= line;
            }
        }

        self.board &= !to_clear;
    }

    pub fn board(&self) -> u64 {
        self.board
    }

    pub fn hand(&self) -> Vec<usize> {
        self.hand.clone()
    }

    pub fn move_count(&self) -> usize {
        self.move_count
    }

}
