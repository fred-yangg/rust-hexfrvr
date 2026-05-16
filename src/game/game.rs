use std::collections::{HashMap};
use std::vec::IntoIter;
use macroquad::rand::ChooseRandom;
use crate::game::{Placement, Strategy};
use crate::game::piece::{in_bounds_moves_by_piece, PIECE_BAG};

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
            hand: PIECE_BAG.choose_multiple(3).collect::<Vec<_>>().into_iter().map(|&x| x).collect(),
            move_count: 0,
        }
    }

    pub fn play_strategy(&mut self, strategy: &Strategy) -> Result<(), GameError> {
        let next_move = (strategy.next_move)(self)?;
        self.play_move(next_move);
        println!("Played move: {:?}", next_move);
        Ok(())
    }

    pub fn all_playable_moves(&self) -> HashMap<usize, Vec<Placement>> {
        let mut move_map = HashMap::new();
        for piece_id in self.hand.iter() {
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

    fn play_move(&mut self, placement: Placement) {
        self.board |= placement;
        self.move_count += 1;
        // todo: check for line clears
    }

    pub fn hand(&self) -> Vec<usize> {
        self.hand.clone()
    }

    pub fn move_count(&self) -> usize {
        self.move_count
    }

    pub fn bit_iter(&self) -> IntoIter<bool> {
        (0..61)
            .map(|i| {
                (self.board >> i) & 1 == 1
            })
            .collect::<Vec<bool>>()
            .into_iter()
    }
}