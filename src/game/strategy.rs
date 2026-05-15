use crate::game::{Game, GameError, Placement};

pub trait Strategy {
    fn next_move(&self, game: &Game) -> Result<Placement, GameError>;
}