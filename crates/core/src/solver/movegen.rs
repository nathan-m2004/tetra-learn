use std::collections::VecDeque;

use crate::board::{TSpinKind, BOARD_HEIGHT, BOARD_WIDTH};
use crate::game::{SPAWN_X, SPAWN_Y};
use crate::piece::{Piece, Placement, Rotation};
use crate::srs::{kick_table, RotateDir};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CandidateMove {
    pub placement: Placement,
    pub t_spin: TSpinKind,
}

#[inline]
pub fn is_occupied_rows(rows: &[u16; BOARD_HEIGHT], x: i8, y: i8) -> bool {
    if x < 0 || x >= BOARD_WIDTH as i8 || y < 0 {
        return true;
    }
    if y >= BOARD_HEIGHT as i8 {
        return false;
    }
    (rows[y as usize] & (1 << x)) != 0
}

#[inline]
pub fn collides_rows(rows: &[u16; BOARD_HEIGHT], piece: Piece, rot: Rotation, x: i8, y: i8) -> bool {
    for (dx, dy) in piece.cells(rot) {
        if is_occupied_rows(rows, x + dx, y + dy) {
            return true;
        }
    }
    false
}

#[inline]
pub fn hard_drop_y_rows(
    rows: &[u16; BOARD_HEIGHT],
    piece: Piece,
    rot: Rotation,
    x: i8,
    mut y: i8,
) -> i8 {
    while !collides_rows(rows, piece, rot, x, y - 1) {
        y -= 1;
    }
    y
}

#[inline]
pub fn detect_t_spin_rows(
    rows: &[u16; BOARD_HEIGHT],
    piece: Piece,
    rot: Rotation,
    x: i8,
    y: i8,
    last_was_rotation: bool,
    kick_index: usize,
) -> TSpinKind {
    if piece != Piece::T || !last_was_rotation {
        return TSpinKind::None;
    }

    let tl = is_occupied_rows(rows, x - 1, y + 1);
    let tr = is_occupied_rows(rows, x + 1, y + 1);
    let bl = is_occupied_rows(rows, x - 1, y - 1);
    let br = is_occupied_rows(rows, x + 1, y - 1);

    let occupied_corners = (tl as u8) + (tr as u8) + (bl as u8) + (br as u8);
    if occupied_corners < 3 {
        return TSpinKind::None;
    }

    if kick_index == 4 {
        return TSpinKind::Full;
    }

    let front_both = match rot {
        Rotation::North => tl && tr,
        Rotation::East => tr && br,
        Rotation::South => bl && br,
        Rotation::West => tl && bl,
    };

    if front_both {
        TSpinKind::Full
    } else {
        TSpinKind::Mini
    }
}

#[inline]
fn t_spin_rank(kind: TSpinKind) -> u8 {
    match kind {
        TSpinKind::None => 0,
        TSpinKind::Mini => 1,
        TSpinKind::Full => 2,
    }
}

#[inline]
fn state_index(x: i8, y: i8) -> usize {
    (y as usize) * BOARD_WIDTH + (x as usize)
}

#[inline]
fn canonical_cells_key(p: Placement) -> u32 {
    let mut vals = [0u8; 4];
    for (i, (cx, cy)) in p.cells().into_iter().enumerate() {
        vals[i] = ((cy.max(0) as u8) * (BOARD_WIDTH as u8)) + (cx.max(0) as u8);
    }
    vals.sort_unstable();
    u32::from_le_bytes(vals)
}

fn max_board_height(rows: &[u16; BOARD_HEIGHT]) -> i8 {
    for y in (0..BOARD_HEIGHT).rev() {
        if rows[y] != 0 {
            return (y + 1) as i8;
        }
    }
    0
}

fn record_candidate(
    candidates: &mut Vec<(u32, CandidateMove)>,
    placement: Placement,
    t_spin: TSpinKind,
) {
    let key = canonical_cells_key(placement);
    if let Some((_, existing)) = candidates.iter_mut().find(|(k, _)| *k == key) {
        if t_spin_rank(t_spin) > t_spin_rank(existing.t_spin) {
            existing.placement = placement;
            existing.t_spin = t_spin;
        }
    } else {
        candidates.push((key, CandidateMove { placement, t_spin }));
    }
}

/// Generates all reachable grounded placements for `piece` using SRS+ BFS.
/// Correctly discovers overhangs, tucks, wall kicks, and T-Spins.
pub fn generate_moves(rows: &[u16; BOARD_HEIGHT], piece: Piece) -> Vec<CandidateMove> {
    if collides_rows(rows, piece, Rotation::North, SPAWN_X, SPAWN_Y) {
        return Vec::new();
    }

    let mut visited = [0u8; BOARD_WIDTH * BOARD_HEIGHT];
    let mut queue: VecDeque<(i8, i8, Rotation)> = VecDeque::with_capacity(128);
    let mut candidates: Vec<(u32, CandidateMove)> = Vec::with_capacity(64);

    // Every piece rotation has dy >= -2, so starting at max_h + 3 is guaranteed
    // obstacle-free above the stack and skips empty sky rows exactly.
    let max_h = max_board_height(rows);
    let start_y = if max_h + 3 < SPAWN_Y {
        max_h + 3
    } else {
        SPAWN_Y
    };

    visited[state_index(SPAWN_X, start_y)] |= 1 << (Rotation::North as u8);
    queue.push_back((SPAWN_X, start_y, Rotation::North));

    if collides_rows(rows, piece, Rotation::North, SPAWN_X, start_y - 1) {
        record_candidate(
            &mut candidates,
            Placement::new(piece, Rotation::North, SPAWN_X, start_y),
            TSpinKind::None,
        );
    }

    let dirs = [RotateDir::Cw, RotateDir::Ccw, RotateDir::Flip180];

    while let Some((x, y, rot)) = queue.pop_front() {
        // Horizontal and soft-drop translations
        for (nx, ny) in [(x - 1, y), (x + 1, y), (x, y - 1)] {
            if nx < 0 || nx >= BOARD_WIDTH as i8 || ny < 0 || ny >= BOARD_HEIGHT as i8 {
                continue;
            }
            if collides_rows(rows, piece, rot, nx, ny) {
                continue;
            }
            if collides_rows(rows, piece, rot, nx, ny - 1) {
                record_candidate(
                    &mut candidates,
                    Placement::new(piece, rot, nx, ny),
                    TSpinKind::None,
                );
            }
            let idx = state_index(nx, ny);
            let bit = 1u8 << (rot as u8);
            if (visited[idx] & bit) == 0 {
                visited[idx] |= bit;
                queue.push_back((nx, ny, rot));
            }
        }

        // Rotations with SRS+ wall kicks (skip redundant rotations for O piece)
        if piece != Piece::O {
            for dir in dirs {
                let to = dir.apply(rot);
                let kicks = kick_table(piece, rot, to);
                for (kick_idx, &(kx, ky)) in kicks.iter().enumerate() {
                    let nx = x + kx;
                    let ny = y + ky;
                    if nx < 0 || nx >= BOARD_WIDTH as i8 || ny < 0 || ny >= BOARD_HEIGHT as i8 {
                        continue;
                    }
                    if collides_rows(rows, piece, to, nx, ny) {
                        continue;
                    }
                    if collides_rows(rows, piece, to, nx, ny - 1) {
                        let t_spin =
                            detect_t_spin_rows(rows, piece, to, nx, ny, true, kick_idx);
                        record_candidate(
                            &mut candidates,
                            Placement::new(piece, to, nx, ny),
                            t_spin,
                        );
                    }
                    let idx = state_index(nx, ny);
                    let bit = 1u8 << (to as u8);
                    if (visited[idx] & bit) == 0 {
                        visited[idx] |= bit;
                        queue.push_back((nx, ny, to));
                    }
                    break;
                }
            }
        }
    }

    candidates.into_iter().map(|(_, m)| m).collect()
}
