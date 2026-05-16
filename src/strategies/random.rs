use crate::game::{Game, GameError, Placement, Strategy};
use macroquad::rand::ChooseRandom;

fn next_move(game: &Game) -> Result<(usize, Placement), GameError> {
    match game.all_playable_moves().choose() {
        Some(&next_move) => Ok(next_move),
        None => Err(GameError::OutOfMoves),
    }
}

pub static RANDOM_STRATEGY: Strategy = Strategy {
    name: "Random",
    next_move,
};
