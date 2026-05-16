use crate::game::{Game, GameError, Placement};
pub type StrategyFn = fn(game: &Game) -> Result<(usize, Placement), GameError>;
pub struct Strategy {
    pub name: &'static str,
    pub next_move: StrategyFn,
}