use std::sync::OnceLock;
use macroquad::rand::ChooseRandom;
use crate::game::{position_bitmap, Game, GameError, Placement, Strategy, POSITIONS};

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


fn score(board: u64) -> u32 {
    let mut score: u32 = 0;
    for &check in checks() {
        if board & check == 0 {
            score += 1;
        }
    }
    score
}

fn next_move(game: &Game, max_depth: u32) -> Result<(usize, Placement), GameError> {
    fn visit(ranked_moves: &mut Vec<(u32, (usize, Placement))>, max_depth: u32, game: &Game, first_move: Option<(usize, Placement)>, depth: u32, score_acc: u32) {
        if depth == max_depth {
            if let Some(first_move) = first_move {
                ranked_moves.push((score_acc, first_move));
            }
            return;
        }

        for (piece_id, placement) in game.all_playable_moves() {
            let lookahead = game.forecast_move(piece_id, placement);
            let move_score = score(lookahead.board());
            let new_score_acc = score_acc + move_score * (checks().len() + 1).pow(depth) as u32;

            visit(ranked_moves, max_depth, &lookahead, first_move.or(Some((piece_id, placement))), depth + 1, new_score_acc);
        }
    }

    let mut ranked_moves = vec![];
    visit(&mut ranked_moves, max_depth, game, None, 0, 0);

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
        None => Err(GameError::OutOfMoves(None)),
    }
}

fn next_move_1(game: &Game) -> Result<(usize, Placement), GameError> {
    next_move(game, 1)
}

fn next_move_2(game: &Game) -> Result<(usize, Placement), GameError> {
    next_move(game, 2)
}

fn next_move_3(game: &Game) -> Result<(usize, Placement), GameError> {
    next_move(game, 3)
}

pub static VOID_COHESION_D1: Strategy = Strategy {
    name: "Void Cohesion, Depth 1",
    next_move: next_move_1,
};

pub static VOID_COHESION_D2: Strategy = Strategy {
    name: "Void Cohesion, Depth 2",
    next_move: next_move_2,
};

pub static VOID_COHESION_D3: Strategy = Strategy {
    name: "Void Cohesion, Depth 3",
    next_move: next_move_3,
};
