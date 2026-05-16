use std::collections::HashMap;
use crate::game::{Game, GameError, Placement, Strategy};
use macroquad::rand::ChooseRandom;

fn next_move(game: &Game) -> Result<(usize, Placement), GameError> {
    let playable_moves: HashMap<usize, Vec<Placement>> = game.all_playable_moves();
    let all_moves: Vec<_> = playable_moves
        .iter().flat_map(|(piece_id, placements)| {
            placements.iter().map(|placement| {
                (*piece_id, *placement)
            })
        })
        .collect();

    match all_moves.choose() {
        Some(&next_move) => Ok(next_move),
        None => Err(GameError::OutOfMoves),
    }
}

pub static RANDOM_STRATEGY: Strategy = Strategy {
    name: "Random",
    next_move,
};
