use std::collections::HashMap;
use crate::game::{Game, GameError, Placement, Strategy};
use macroquad::rand::ChooseRandom;

pub struct RandomStrategy {}
impl Strategy for RandomStrategy {
    fn next_move(&self, game: &Game) -> Result<Placement, GameError> {
        let playable_moves: HashMap<usize, Vec<Placement>> = game.all_playable_moves();
        let all_moves = playable_moves
            .into_values()
            .flatten()
            .collect::<Vec<Placement>>();

        match all_moves.choose() {
            Some(&placement) => Ok(placement),
            None => Err(GameError::OutOfMoves),
        }
    }
}