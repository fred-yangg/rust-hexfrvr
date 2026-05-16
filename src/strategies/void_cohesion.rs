use std::collections::HashMap;
use std::sync::OnceLock;
use macroquad::rand::ChooseRandom;
use crate::game::{position_bitmap, Game, GameError, Placement, Position, Strategy, POSITIONS};

static CHECKS: OnceLock<Vec<u64>> = OnceLock::new();
fn checks() -> &'static Vec<u64> {
    CHECKS.get_or_init(|| {
        let mut all_checks = vec![];
        let to_check = [(1, 0), (0, 1), (1, 1)];

        for position in POSITIONS {
            for (dr, dc) in &to_check {
                let other = (position.0 + dr, position.1 + dc);
                if position_bitmap().contains_key(&other) {
                    let check = (1 << position_bitmap()[&position]) | (1 << position_bitmap()[&other]);
                    all_checks.push(check);
                }
            }
        }

        all_checks
    })
}

fn next_move(game: &Game) -> Result<(usize, Placement), GameError> {
    let ranked_moves: Vec<_> = game.all_playable_moves().into_iter().map(|(piece_id, placement)| {
        let lookahead = game.forecast_move(piece_id, placement);

        let mut score: u32 = 0;
        for &check in checks() {
            if lookahead.board() & check == 0 {
                score += 1;
            }
        }

        (score, (piece_id, placement))
    }).collect();

    let mut max = 0;
    let mut top_moves = vec![];

    for (score, movement) in ranked_moves {
        match score.cmp(&max) {
            std::cmp::Ordering::Greater => { max = score; top_moves = vec![movement]; }
            std::cmp::Ordering::Equal => { top_moves.push(movement); }
            std::cmp::Ordering::Less => {}
        }
    }

    match top_moves.choose() {
        Some(&next_move) => Ok(next_move),
        None => Err(GameError::OutOfMoves),
    }
}

pub static VOID_COHESION: Strategy = Strategy {
    name: "Void Cohesion",
    next_move,
};
