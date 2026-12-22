use crate::piece::{Piece, Rotation};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RotateDir {
    Cw,
    Ccw,
    Flip180,
}

impl RotateDir {
    #[inline]
    pub const fn apply(self, rot: Rotation) -> Rotation {
        match self {
            RotateDir::Cw => rot.cw(),
            RotateDir::Ccw => rot.ccw(),
            RotateDir::Flip180 => rot.flip180(),
        }
    }
}

// Standard SRS / SRS+ kick tables for J, L, S, T, Z (bottom-up coordinates: +y is up).
const JLSTZ_0_R: [(i8, i8); 5] = [(0, 0), (-1, 0), (-1, 1), (0, -2), (-1, -2)];
const JLSTZ_R_0: [(i8, i8); 5] = [(0, 0), (1, 0), (1, -1), (0, 2), (1, 2)];
const JLSTZ_R_2: [(i8, i8); 5] = [(0, 0), (1, 0), (1, -1), (0, 2), (1, 2)];
const JLSTZ_2_R: [(i8, i8); 5] = [(0, 0), (-1, 0), (-1, 1), (0, -2), (-1, -2)];
const JLSTZ_2_L: [(i8, i8); 5] = [(0, 0), (1, 0), (1, 1), (0, -2), (1, -2)];
const JLSTZ_L_2: [(i8, i8); 5] = [(0, 0), (-1, 0), (-1, -1), (0, 2), (-1, 2)];
const JLSTZ_L_0: [(i8, i8); 5] = [(0, 0), (-1, 0), (-1, -1), (0, 2), (-1, 2)];
const JLSTZ_0_L: [(i8, i8); 5] = [(0, 0), (1, 0), (1, 1), (0, -2), (1, -2)];

// TETR.IO SRS+ symmetric I-piece kick tables.
const I_0_R: [(i8, i8); 5] = [(0, 0), (1, 0), (-2, 0), (-2, -1), (1, 2)];
const I_R_0: [(i8, i8); 5] = [(0, 0), (-1, 0), (2, 0), (2, 1), (-1, -2)];
const I_R_2: [(i8, i8); 5] = [(0, 0), (-1, 0), (2, 0), (-1, 2), (2, -1)];
const I_2_R: [(i8, i8); 5] = [(0, 0), (1, 0), (-2, 0), (1, -2), (-2, 1)];
const I_2_L: [(i8, i8); 5] = [(0, 0), (2, 0), (-1, 0), (2, 1), (-1, -2)];
const I_L_2: [(i8, i8); 5] = [(0, 0), (-2, 0), (1, 0), (-2, -1), (1, 2)];
const I_L_0: [(i8, i8); 5] = [(0, 0), (1, 0), (-2, 0), (1, -2), (-2, 1)];
const I_0_L: [(i8, i8); 5] = [(0, 0), (-1, 0), (2, 0), (-1, 2), (2, -1)];

// TETR.IO SRS+ 180-degree kick tables.
const KICK_180_0_2: [(i8, i8); 6] = [(0, 0), (0, 1), (1, 1), (-1, 1), (1, 0), (-1, 0)];
const KICK_180_2_0: [(i8, i8); 6] = [(0, 0), (0, -1), (-1, -1), (1, -1), (-1, 0), (1, 0)];
const KICK_180_R_L: [(i8, i8); 6] = [(0, 0), (1, 0), (1, 2), (1, 1), (0, 2), (0, 1)];
const KICK_180_L_R: [(i8, i8); 6] = [(0, 0), (-1, 0), (-1, 2), (-1, 1), (0, 2), (0, 1)];

const KICK_O: [(i8, i8); 1] = [(0, 0)];

#[inline]
pub fn kick_table(piece: Piece, from: Rotation, to: Rotation) -> &'static [(i8, i8)] {
    use Rotation::*;
    if piece == Piece::O {
        return &KICK_O;
    }

    // 180-degree rotations
    match (from, to) {
        (North, South) => return &KICK_180_0_2,
        (South, North) => return &KICK_180_2_0,
        (East, West) => return &KICK_180_R_L,
        (West, East) => return &KICK_180_L_R,
        _ => {}
    }

    if piece == Piece::I {
        match (from, to) {
            (North, East) => &I_0_R,
            (East, North) => &I_R_0,
            (East, South) => &I_R_2,
            (South, East) => &I_2_R,
            (South, West) => &I_2_L,
            (West, South) => &I_L_2,
            (West, North) => &I_L_0,
            (North, West) => &I_0_L,
            _ => &KICK_O,
        }
    } else {
        match (from, to) {
            (North, East) => &JLSTZ_0_R,
            (East, North) => &JLSTZ_R_0,
            (East, South) => &JLSTZ_R_2,
            (South, East) => &JLSTZ_2_R,
            (South, West) => &JLSTZ_2_L,
            (West, South) => &JLSTZ_L_2,
            (West, North) => &JLSTZ_L_0,
            (North, West) => &JLSTZ_0_L,
            _ => &KICK_O,
        }
    }
}
