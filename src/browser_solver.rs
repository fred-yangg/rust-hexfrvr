use std::io::{self, BufRead, Write};

use crate::game::{Game, PIECE_TYPES, POSITIONS, Piece, placement_by_piece_and_position};
use crate::strategies::{VOID_COHESION_D1, VOID_COHESION_D2, VOID_COHESION_D3};

// Both sides encode a shape as a translation-independent 4 x 4 axial grid.
fn shape_mask(piece: &Piece) -> u16 {
    let min_col = piece.iter().map(|&(_, col)| col).min().unwrap();
    piece.iter().fold(0, |mask, &(row, col)| {
        mask | (1 << (4 * row + col - min_col))
    })
}

fn solve(request: &str) -> Result<String, &'static str> {
    let fields: Vec<_> = request.split_whitespace().collect();
    if fields.len() != 4 && fields.len() != 6 {
        return Err("expected a board, three shapes, and optionally a tutorial slot and anchor");
    }
    let board = u64::from_str_radix(fields[0], 16).map_err(|_| "invalid board")?;
    if board >> POSITIONS.len() != 0 {
        return Err("board exceeds 61 cells");
    }
    let mut hand = [0; 3];
    for (slot, field) in hand.iter_mut().zip(&fields[1..4]) {
        let shape = u16::from_str_radix(field, 16).map_err(|_| "invalid piece")?;
        *slot = PIECE_TYPES
            .iter()
            .position(|p| shape_mask(p) == shape)
            .ok_or("live piece is absent from the solver's piece set")?;
    }
    let game = Game::from_observation(board, hand);
    let (slot, placement, depth) = if fields.len() == 6 {
        let slot = fields[4]
            .parse::<usize>()
            .map_err(|_| "invalid tutorial slot")?;
        let anchor = fields[5]
            .parse::<usize>()
            .map_err(|_| "invalid tutorial anchor")?;
        let key = (
            *hand.get(slot).ok_or("invalid slot")?,
            *POSITIONS.get(anchor).ok_or("invalid anchor")?,
        );
        let placement = *placement_by_piece_and_position()
            .get(&key)
            .ok_or("tutorial move out of bounds")?;
        if placement & board != 0 {
            return Err("tutorial move overlaps occupied cells");
        }
        (slot, placement, 0)
    } else {
        // D3 has no result when every legal branch dies before the third ply.
        let strategies = [
            (3, VOID_COHESION_D3),
            (2, VOID_COHESION_D2),
            (1, VOID_COHESION_D1),
        ];
        let Some((depth, (id, placement))) = strategies
            .iter()
            .find_map(|(depth, strategy)| (strategy.next_move)(&game).ok().map(|mv| (*depth, mv)))
        else {
            return Ok("over".to_string());
        };
        (
            hand.iter().position(|&p| p == id).unwrap(),
            placement,
            depth,
        )
    };
    let next = game.forecast_move(hand[slot], placement).board();
    Ok(format!(
        "{slot} {} {next:x} {depth}",
        placement.trailing_zeros()
    ))
}

pub fn serve() -> io::Result<()> {
    let stdin = io::stdin().lock();
    let mut stdout = io::BufWriter::new(io::stdout().lock());
    for line in stdin.lines() {
        let reply = solve(&line?).unwrap_or_else(|err| format!("error {err}"));
        writeln!(stdout, "{reply}")?;
        stdout.flush()?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shape_signatures_distinguish_every_orientation() {
        let signatures: std::collections::HashSet<_> = PIECE_TYPES.iter().map(shape_mask).collect();
        assert_eq!(signatures.len(), PIECE_TYPES.len());
    }

    #[test]
    fn tutorial_move_predicts_the_line_clear() {
        assert_eq!(
            solve("ce02010080867b 231 431 8421 1 46").unwrap(),
            "1 46 80242010080867b 0"
        );
    }

    #[test]
    fn unknown_shape_and_full_board_are_distinct() {
        assert!(solve("0 0 1 1").is_err());
        assert_eq!(solve("1fffffffffffffff 1 1 1").unwrap(), "over");
    }

    #[test]
    fn plays_surviving_dots_when_no_three_move_sequence_exists() {
        // Every third cell is occupied in all three line directions.
        let board = POSITIONS
            .iter()
            .enumerate()
            .fold(0u64, |mask, (i, (row, col))| {
                mask | (u64::from((row + col) % 3 == 0) << i)
            });
        let one_dot = solve(&format!("{board:x} f f 1")).unwrap();
        assert!(one_dot.starts_with("2 ") && one_dot.ends_with(" 1"));
        let two_dots = solve(&format!("{board:x} 1 f 1")).unwrap();
        assert!(two_dots.ends_with(" 2"));
    }
}
