use crate::piece::{Piece, Rotation};

pub const BOARD_WIDTH: usize = 10;
pub const VISIBLE_HEIGHT: usize = 20;
pub const BOARD_HEIGHT: usize = 24;
pub const FULL_ROW_MASK: u16 = (1 << BOARD_WIDTH) - 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TSpinKind {
    None,
    Mini,
    Full,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Board {
    /// Bitboard rows from bottom (`y = 0`) to top (`y = BOARD_HEIGHT - 1`).
    /// Bit `x` (`0..10`) is set if cell `(x, y)` is occupied.
    pub rows: [u16; BOARD_HEIGHT],
    /// Color IDs (`0` = empty, `1..=7` = `Piece::color_id()`) for rendering.
    pub colors: [[u8; BOARD_WIDTH]; BOARD_HEIGHT],
}

impl Default for Board {
    fn default() -> Self {
        Self::new()
    }
}

impl Board {
    pub const fn new() -> Self {
        Self {
            rows: [0; BOARD_HEIGHT],
            colors: [[0; BOARD_WIDTH]; BOARD_HEIGHT],
        }
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.rows.iter().all(|&r| r == 0)
    }

    #[inline]
    pub fn is_occupied(&self, x: i8, y: i8) -> bool {
        if x < 0 || x >= BOARD_WIDTH as i8 || y < 0 {
            return true;
        }
        if y >= BOARD_HEIGHT as i8 {
            return false;
        }
        (self.rows[y as usize] & (1 << x)) != 0
    }

    #[inline]
    pub fn set_cell(&mut self, x: usize, y: usize, color_id: u8) {
        if x < BOARD_WIDTH && y < BOARD_HEIGHT {
            self.rows[y] |= 1 << x;
            self.colors[y][x] = color_id;
        }
    }

    #[inline]
    pub fn collides(&self, piece: Piece, rot: Rotation, x: i8, y: i8) -> bool {
        for (dx, dy) in piece.cells(rot) {
            if self.is_occupied(x + dx, y + dy) {
                return true;
            }
        }
        false
    }

    #[inline]
    pub fn hard_drop_y(&self, piece: Piece, rot: Rotation, x: i8, mut y: i8) -> i8 {
        while !self.collides(piece, rot, x, y - 1) {
            y -= 1;
        }
        y
    }

    /// Detects T-Spin using the Guideline 3-corner rule + front-corner check.
    /// Kick index 4 (the 5th test, `±1, ±2`) upgrades Mini to Full.
    pub fn detect_t_spin(
        &self,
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

        let tl = self.is_occupied(x - 1, y + 1);
        let tr = self.is_occupied(x + 1, y + 1);
        let bl = self.is_occupied(x - 1, y - 1);
        let br = self.is_occupied(x + 1, y - 1);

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

    /// Locks the piece onto the board and clears any completed lines.
    /// Returns the number of cleared lines (`0..=4`).
    pub fn lock_piece(&mut self, piece: Piece, rot: Rotation, x: i8, y: i8) -> u8 {
        let cid = piece.color_id();
        for (dx, dy) in piece.cells(rot) {
            let cx = x + dx;
            let cy = y + dy;
            if cx >= 0 && cx < BOARD_WIDTH as i8 && cy >= 0 && cy < BOARD_HEIGHT as i8 {
                self.rows[cy as usize] |= 1 << cx;
                self.colors[cy as usize][cx as usize] = cid;
            }
        }

        let mut cleared = 0u8;
        let mut write_y = 0usize;
        for read_y in 0..BOARD_HEIGHT {
            if self.rows[read_y] == FULL_ROW_MASK {
                cleared += 1;
            } else {
                if write_y != read_y {
                    self.rows[write_y] = self.rows[read_y];
                    self.colors[write_y] = self.colors[read_y];
                }
                write_y += 1;
            }
        }
        while write_y < BOARD_HEIGHT {
            self.rows[write_y] = 0;
            self.colors[write_y] = [0; BOARD_WIDTH];
            write_y += 1;
        }

        cleared
    }
}
