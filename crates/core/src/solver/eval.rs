use crate::board::{TSpinKind, BOARD_HEIGHT, BOARD_WIDTH, FULL_ROW_MASK};
use crate::piece::Placement;
use crate::solver::MidgameStyle;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BoardFeatures {
    pub heights: [u8; BOARD_WIDTH],
    pub max_height: i32,
    pub bumpiness: i32,
    pub holes: i32,
    pub covered_cells: i32,
    pub row_transitions: i32,
    pub col_transitions: i32,
    pub t_spin_cavity: i32,
}

/// Fast bitboard-only lock operating directly on `[u16; 24]` (no `colors` copy).
/// Returns `(new_rows, lines_cleared)`.
pub fn lock_rows(rows: &[u16; BOARD_HEIGHT], placement: Placement) -> ([u16; BOARD_HEIGHT], u8) {
    let mut next = *rows;
    for (cx, cy) in placement.cells() {
        if cx >= 0 && cx < BOARD_WIDTH as i8 && cy >= 0 && cy < BOARD_HEIGHT as i8 {
            next[cy as usize] |= 1 << cx;
        }
    }

    let mut cleared = 0u8;
    let mut write_y = 0usize;
    for read_y in 0..BOARD_HEIGHT {
        if next[read_y] == FULL_ROW_MASK {
            cleared += 1;
        } else {
            if write_y != read_y {
                next[write_y] = next[read_y];
            }
            write_y += 1;
        }
    }
    while write_y < BOARD_HEIGHT {
        next[write_y] = 0;
        write_y += 1;
    }

    (next, cleared)
}

pub fn extract_features(rows: &[u16; BOARD_HEIGHT]) -> BoardFeatures {
    let mut heights = [0u8; BOARD_WIDTH];
    let mut max_height = 0i32;

    for (x, height) in heights.iter_mut().enumerate() {
        let mask = 1u16 << x;
        for y in (0..BOARD_HEIGHT).rev() {
            if (rows[y] & mask) != 0 {
                let h = (y + 1) as u8;
                *height = h;
                if (h as i32) > max_height {
                    max_height = h as i32;
                }
                break;
            }
        }
    }

    let mut bumpiness = 0i32;
    for pair in heights.windows(2) {
        bumpiness += (pair[0] as i32 - pair[1] as i32).abs();
    }

    let mut holes = 0i32;
    let mut covered_cells = 0i32;
    let mut col_transitions = 0i32;

    for (x, &col_h) in heights.iter().enumerate() {
        let mask = 1u16 << x;
        let h = col_h as usize;
        let mut seen_hole = false;
        let mut prev_filled = true; // Floor counts as filled

        for &row in &rows[..h] {
            let filled = (row & mask) != 0;
            if filled != prev_filled {
                col_transitions += 1;
                prev_filled = filled;
            }
            if !filled {
                holes += 1;
                seen_hole = true;
            } else if seen_hole {
                covered_cells += 1;
            }
        }
        // Top transition from highest block to empty sky
        if prev_filled && h > 0 {
            col_transitions += 1;
        }
    }

    let mut row_transitions = 0i32;
    for &row in &rows[..(max_height as usize)] {
        let mut prev_filled = true; // Left wall counts as filled
        for x in 0..BOARD_WIDTH {
            let filled = (row & (1u16 << x)) != 0;
            if filled != prev_filled {
                row_transitions += 1;
                prev_filled = filled;
            }
        }
        if !prev_filled {
            row_transitions += 1; // Right wall counts as filled
        }
    }

    let t_spin_cavity = t_spin_cavity_score(rows, &heights);

    BoardFeatures {
        heights,
        max_height,
        bumpiness,
        holes,
        covered_cells,
        row_transitions,
        col_transitions,
        t_spin_cavity,
    }
}

/// Detects TSD cavity patterns: column `c` lower than `c-1` and `c+1`,
/// 3-wide open band above `(c, y+1)`, and overhang at `(c-1, y+2)` or `(c+1, y+2)`.
pub fn t_spin_cavity_score(rows: &[u16; BOARD_HEIGHT], heights: &[u8; BOARD_WIDTH]) -> i32 {
    let mut score = 0i32;
    let is_filled = |x: usize, y: usize| -> bool {
        if y >= BOARD_HEIGHT {
            return false;
        }
        (rows[y] & (1u16 << x)) != 0
    };

    for (c, &col_h) in heights.iter().enumerate().take(BOARD_WIDTH - 1).skip(1) {
        let y = col_h as usize;
        if y + 2 >= BOARD_HEIGHT {
            continue;
        }

        let left_side = is_filled(c - 1, y);
        let right_side = is_filled(c + 1, y);
        if !left_side || !right_side {
            continue;
        }

        // 3-wide space at y + 1 must be open
        if is_filled(c - 1, y + 1) || is_filled(c, y + 1) || is_filled(c + 1, y + 1) {
            continue;
        }

        let left_overhang = is_filled(c - 1, y + 2);
        let right_overhang = is_filled(c + 1, y + 2);
        let center_top_open = !is_filled(c, y + 2);

        if center_top_open && (left_overhang ^ right_overhang) {
            // Classic ready TSD cavity
            score += 2;
        } else if center_top_open && (left_overhang || right_overhang) {
            score += 1;
        }
    }

    score
}

/// Evaluates the immediate reward/penalty of clearing lines with a move.
pub fn clear_score(
    rows_after: &[u16; BOARD_HEIGHT],
    lines: u8,
    t_spin: TSpinKind,
    b2b: bool,
    combo: i32,
    style: MidgameStyle,
) -> i32 {
    let mut score = 0i32;
    let is_empty = lines > 0 && rows_after.iter().all(|&r| r == 0);
    if is_empty {
        score += 2000;
    }

    let is_difficult = lines == 4 || (t_spin != TSpinKind::None && lines > 0);

    match style {
        MidgameStyle::Off => return 0,
        MidgameStyle::TSpinFreestyle => {
            score += match (t_spin, lines) {
                (TSpinKind::Full, 3) => 1400,
                (TSpinKind::Full, 2) => 900,
                (TSpinKind::Full, 1) => 240,
                (TSpinKind::Full, _) => 30,
                (TSpinKind::Mini, 2) => 260,
                (TSpinKind::Mini, 1) => 90,
                (TSpinKind::Mini, _) => 10,
                (TSpinKind::None, 4) => 650,
                (TSpinKind::None, 3) => -20,
                (TSpinKind::None, 2) => -35,
                (TSpinKind::None, 1) => -45,
                _ => 0,
            };
            if b2b && is_difficult {
                score += 180;
            }
            if combo > 0 {
                score += combo * 25;
            }
        }
        MidgameStyle::Lst73 => {
            score += match (t_spin, lines) {
                (TSpinKind::Full, 3) => 1200,
                (TSpinKind::Full, 2) => 850,
                (TSpinKind::Full, 1) => 180,
                (TSpinKind::Mini, 1) => 60,
                (TSpinKind::None, 4) => 750,
                (TSpinKind::None, 3) => -15,
                (TSpinKind::None, 2) => -30,
                (TSpinKind::None, 1) => -40,
                _ => 0,
            };
            if b2b && is_difficult {
                score += 160;
            }
            if combo > 0 {
                score += combo * 20;
            }
        }
        MidgameStyle::Downstack => {
            score += match (t_spin, lines) {
                (TSpinKind::Full, 3) => 900,
                (TSpinKind::Full, 2) => 550,
                (TSpinKind::Full, 1) => 260,
                (TSpinKind::None, 4) => 600,
                (_, l) if l > 0 => (l as i32) * 160,
                _ => 0,
            };
            if combo > 0 {
                score += combo * 40;
            }
        }
    }

    score
}

/// Evaluates a board state after a lock according to the chosen `MidgameStyle`.
pub fn evaluate(
    rows: &[u16; BOARD_HEIGHT],
    lines_cleared: u8,
    t_spin: TSpinKind,
    b2b: bool,
    combo: i32,
    style: MidgameStyle,
) -> i32 {
    if style == MidgameStyle::Off {
        return 0;
    }

    let f = extract_features(rows);
    let mut score = clear_score(rows, lines_cleared, t_spin, b2b, combo, style);

    match style {
        MidgameStyle::Off => 0,
        MidgameStyle::TSpinFreestyle => {
            score -= f.holes * 140;
            score -= f.covered_cells * 35;
            score -= f.bumpiness * 12;
            score -= f.row_transitions * 10;
            score -= f.col_transitions * 10;
            score -= f.max_height * f.max_height * 2;
            if f.max_height > 12 {
                score -= (f.max_height - 12) * 80;
            }
            score += f.t_spin_cavity * 140;
            score
        }
        MidgameStyle::Lst73 => {
            score -= f.holes * 200;
            score -= f.covered_cells * 50;
            score -= f.bumpiness * 8;
            score -= f.row_transitions * 12;
            score -= f.col_transitions * 12;
            score -= f.max_height * f.max_height * 2;
            if f.max_height > 14 {
                score -= (f.max_height - 14) * 90;
            }

            // Reward flat left 7 columns (0..7)
            let mut left_bumpiness = 0i32;
            for x in 0..6 {
                left_bumpiness += (f.heights[x] as i32 - f.heights[x + 1] as i32).abs();
            }
            score -= left_bumpiness * 22;

            // Reward a clean well in column 7, 8, or 9 (preferring 7 or 9)
            let mut best_well_bonus = i32::MIN;
            for &well_col in &[7usize, 9usize, 8usize] {
                let wh = f.heights[well_col] as i32;
                let left_h = f.heights[well_col - 1] as i32;
                let right_h = if well_col + 1 < BOARD_WIDTH {
                    f.heights[well_col + 1] as i32
                } else {
                    left_h
                };
                let depth = left_h.min(right_h) - wh;
                let pref = if well_col == 7 || well_col == 9 { 18 } else { 0 };
                let bonus = depth.clamp(-4, 4) * 28 + pref - wh * 12;
                if bonus > best_well_bonus {
                    best_well_bonus = bonus;
                }
            }
            score += best_well_bonus;
            score += f.t_spin_cavity * 90;
            score
        }
        MidgameStyle::Downstack => {
            score -= f.holes * 260;
            score -= f.covered_cells * 90;
            score -= f.max_height * 35 + f.max_height * f.max_height * 3;
            score -= f.row_transitions * 25;
            score -= f.col_transitions * 20;
            score -= f.bumpiness * 10;
            score
        }
    }
}
