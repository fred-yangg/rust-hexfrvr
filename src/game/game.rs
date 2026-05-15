use std::collections::HashSet;
use std::vec::IntoIter;
use macroquad::rand::ChooseRandom;
use rand::random;
use crate::game::{Piece, Position};
use crate::game::piece::PIECE_BAG;

pub struct Game {
    board: u64,
    hand: Vec<usize>,
}

impl Game {
    pub const POSITIONS: [Position; 61] = [
        (0, 0), (0, 1), (0, 2), (0, 3), (0, 4),
        (1, 0), (1, 1), (1, 2), (1, 3), (1, 4), (1, 5),
        (2, 0), (2, 1), (2, 2), (2, 3), (2, 4), (2, 5), (2, 6),
        (3, 0), (3, 1), (3, 2), (3, 3), (3, 4), (3, 5), (3, 6), (3, 7),
        (4, 0), (4, 1), (4, 2), (4, 3), (4, 4), (4, 5), (4, 6), (4, 7), (4, 8),
        (5, 1), (5, 2), (5, 3), (5, 4), (5, 5), (5, 6), (5, 7), (5, 8),
        (6, 2), (6, 3), (6, 4), (6, 5), (6, 6), (6, 7), (6, 8),
        (7, 3), (7, 4), (7, 5), (7, 6), (7, 7), (7, 8),
        (8, 4), (8, 5), (8, 6), (8, 7), (8, 8)
    ];

    pub fn new() -> Self {
        Self {
            board: 0b000_00000_000000_0000000_00000000_000000000_00000000_0000000_000000_00000,
            hand: (0..3).map(|_| { *PIECE_BAG.choose().unwrap() }).collect::<Vec<usize>>(),
        }
    }

    pub fn board(&self) -> u64 {
        self.board
    }

    pub fn hand(&self) -> Vec<usize> {
        self.hand.clone()
    }

    pub fn bit_iter(&self) -> IntoIter<bool> {
        (0..61).map(|i| {(self.board >> i) & 1 == 1 }).collect::<Vec<bool>>().into_iter()
    }
}