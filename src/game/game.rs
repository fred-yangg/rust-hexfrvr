use std::collections::{HashMap};
use macroquad::rand::ChooseRandom;
use crate::game::{Placement, Strategy, in_bounds_moves_by_piece, line_clear_checks_by_move, PIECE_BAG};

#[derive(Debug)]
pub enum GameError {
    OutOfMoves
}

pub struct Game {
    board: u64,
    hand: Vec<usize>,
    move_count: usize,
}

impl Game {
    pub fn new() -> Self {
        Self {
            board: 0b000_00000_000000_0000000_00000000_000000000_00000000_0000000_000000_00000,
            hand: PIECE_BAG.choose_multiple(3).copied().collect(),
            move_count: 0,
        }
    }

    pub fn play_strategy(&mut self, strategy: &Strategy) -> Result<Placement, GameError> {
        let (piece_id, placement) = (strategy.next_move)(self)?;
        self.play_move(piece_id, placement);
        Ok(placement)
    }

    pub fn all_playable_moves(&self) -> HashMap<usize, Vec<Placement>> {
        let mut move_map = HashMap::new();
        for piece_id in &self.hand {
            if move_map.contains_key(piece_id) {
                continue;
            }

            let playable_moves = in_bounds_moves_by_piece()[piece_id]
                .iter()
                .filter_map(|placement| {
                    if self.check_move_playable(*placement) {
                        Some(*placement)
                    } else {
                        None
                    }
                });

            move_map.insert(*piece_id, playable_moves.collect());
        }

        move_map
    }

    fn check_move_playable(&self, placement: Placement) -> bool {
        (self.board & placement) == 0
    }

    fn play_move(&mut self, piece_id: usize, placement: Placement) {
        self.board |= placement;
        self.move_count += 1;
        self.perform_line_clears(placement);

        if let Some(played_piece_id) = self.hand.iter_mut().find(|x| **x == piece_id) {
            *played_piece_id = *PIECE_BAG.choose().unwrap();
        }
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