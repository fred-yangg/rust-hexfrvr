use std::collections::HashMap;
use std::sync::OnceLock;

pub type Position = (i32, i32);
pub type Piece = [Position; 4];
pub type Placement = u64;
pub type Line = u64;

pub static PIECE_TYPES: [Piece; 25] = [
    // lines
    [(0,0), (1,0), (2,0), (3,0)], // /
    [(0,0), (1,1), (2,2), (3,3)], // \
    [(0,0), (0,1), (0,2), (0,3)], // -

    // rhombuses
    [(0,0), (0,1), (1,0), (1,1)], // S
    [(0,0), (0,1), (1,1), (1,2)], // Z
    [(0,0), (1,0), (1,1), (2,1)], // O

    // cups
    [(0,0), (1,0), (2,1), (2,2)], // ( up tilt
    [(0,0), (0,1), (1,0), (2,1)], // ( down tilt
    [(0,0), (1,1), (2,0), (2,1)], // ) up tilt
    [(0,0), (0,1), (1,2), (2,2)], // ) down tilt
    [(0,0), (1,1), (1,2), (0,2)], // u
    [(0,0), (0,1), (1,0), (1,2)], // n

    // dot
    [(0,0), (0,0), (0,0), (0,0)],

    // P shapes
    [(0,0), (0,1), (1,1), (2,2)],   // P up tilt
    [(0,0), (1,0), (1,1), (2,0)],   // P down tilt
    [(0,0), (1,0), (2,0), (1,-1)],  // d up tilt
    [(0,0), (1,1), (2,2), (2,1)],   // d down tilt
    [(0,0), (0,1), (0,2), (1,2)],   // P face down
    [(0,0), (1,0), (1,1), (1,2)],   // P face up

    // L shapes
    [(0,0), (1,1), (2,2), (1,2)],   // L up tilt
    [(0,0), (1,0), (2,0), (2,1)],   // L down tilt
    [(0,0), (0,1), (1,1), (2,1)],   // 7 up tilt
    [(0,0), (1,0), (1,1), (2,2)],   // 7 down tilt
    [(0,0), (0,1), (0,2), (1,1)],   // L face down
    [(0,0), (1,0), (1,1), (1,-1)],  // L face up
];

pub static PIECE_BAG: [usize; 36] = [
    0,  0,  1,  1,  2,  2,  // lines
    3,  3,  4,  4,  5,  5,  // rhombuses
    6,  7,  8,  9,  10, 11, // cups
    12, 12, 12, 12, 12, 12, // dots
    13, 14, 15, 16, 17, 18, // P shapes
    19, 20, 21, 22, 23, 24, // L shapes
];

pub static POSITIONS: [Position; 61] = [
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

static POSITION_BITMAP: OnceLock<HashMap<Position, usize>> = OnceLock::new();
pub fn position_bitmap() -> &'static HashMap<Position, usize> {
    POSITION_BITMAP.get_or_init(||
        POSITIONS
            .iter()
            .enumerate()
            .map(|(i, &pos)| (pos, i))
            .collect()
    )
}

static IN_BOUNDS_MOVES_BY_PIECE: OnceLock<HashMap<usize, Vec<Placement>>> = OnceLock::new();
pub fn in_bounds_moves_by_piece() -> &'static HashMap<usize, Vec<Placement>> {
    IN_BOUNDS_MOVES_BY_PIECE.get_or_init(|| {
        let mut move_map = HashMap::new();

        for piece_id in 0_usize..25  {
            let piece = PIECE_TYPES[piece_id];
            for position in &POSITIONS {
                let mut game_move = 0;
                let mut success = true;

                for hex in piece {
                    let placement = (position.0 + hex.0, position.1 + hex.1);

                    if position_bitmap().contains_key(&placement) {
                        game_move |= 1 << position_bitmap()[&placement];
                    } else {
                        success = false;
                        break;
                    }
                }

                if success {
                    move_map.entry(piece_id).or_insert(vec![]).push(game_move);
                }
            }
        }

        move_map
    })
}

static PLACEMENT_BY_PIECE_AND_POSITION: OnceLock<HashMap<(usize, Position), Placement>> = OnceLock::new();
pub fn placement_by_piece_and_position() -> &'static HashMap<(usize, Position), Placement> {
    PLACEMENT_BY_PIECE_AND_POSITION.get_or_init(|| {
        let mut move_map = HashMap::new();

        for piece_id in 0_usize..25  {
            let piece = PIECE_TYPES[piece_id];
            for position in &POSITIONS {
                let mut game_move = 0;
                let mut success = true;

                for hex in piece {
                    let placement = (position.0 + hex.0, position.1 + hex.1);

                    if position_bitmap().contains_key(&placement) {
                        game_move |= 1 << position_bitmap()[&placement];
                    } else {
                        success = false;
                        break;
                    }
                }

                if success {
                    move_map.insert((piece_id, *position), game_move);
                }
            }
        }

        move_map
    })
}

fn set_bits(n: u64) -> Vec<usize> {
    let mut result = vec![];
    let mut n = n;
    while n != 0 {
        let i = n.trailing_zeros();
        result.push(i as usize);
        n &= n - 1;  // clear lowest set bit
    }
    result
}

static LINE_CLEAR_CHECKS_BY_MOVE: OnceLock<HashMap<Placement, Vec<Line>>> = OnceLock::new();
pub fn line_clear_checks_by_move() -> &'static HashMap<Placement, Vec<Line>> {
    LINE_CLEAR_CHECKS_BY_MOVE.get_or_init(|| {
        let mut line_checks_map = HashMap::new();

        for in_bounds_moves in in_bounds_moves_by_piece().values() {
            for placement in in_bounds_moves {
                let mut checks = vec![];
                let placement_positions = set_bits(*placement)
                    .into_iter()
                    .map(|i| POSITIONS[i])
                    .collect::<Vec<Position>>();
                let rows = placement_positions
                    .iter()
                    .map(|(row, _)| row);
                let cols = placement_positions
                    .iter()
                    .map(|(_, col)| col);
                let diags = placement_positions
                    .iter()
                    .map(|(row, col)| col - row);

                for row in rows {
                    let col_start = 0.max(row - 4);
                    let col_end = 9.min(row + 5);

                    let mut line = 0;
                    for col in col_start..col_end {
                        line |= 1 << position_bitmap()[&(*row, col)];
                    }
                    checks.push(line);
                }

                for col in cols {
                    let row_start = 0.max(col - 4);
                    let row_end = 9.min(col + 5);

                    let mut line = 0;
                    for row in row_start..row_end {
                        line |= 1 << position_bitmap()[&(row, *col)];
                    }
                    checks.push(line);
                }

                for diag in diags {
                    let diag_mag = diag.abs();
                    let start = if diag < 0 { (diag_mag, 0) } else { (0, diag_mag) };
                    let size = 9 - diag_mag;

                    let mut line = 0;
                    for i in 0..size {
                        line |= 1 << position_bitmap()[&(start.0 + i, start.1 + i)];
                    }
                    checks.push(line);
                }

                line_checks_map.insert(*placement, checks);
            }
        }
        line_checks_map
    })
}

