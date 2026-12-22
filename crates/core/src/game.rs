use std::collections::VecDeque;

use crate::bag::BagGenerator;
use crate::board::{Board, TSpinKind};
use crate::piece::{Piece, Placement, Rotation};
use crate::srs::{kick_table, RotateDir};

pub const SPAWN_X: i8 = 4;
pub const SPAWN_Y: i8 = 20;
pub const NEXT_QUEUE_LEN: usize = 5;
const MAX_UNDO_HISTORY: usize = 200;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ActivePiece {
    pub piece: Piece,
    pub rot: Rotation,
    pub x: i8,
    pub y: i8,
    pub last_was_rotation: bool,
    pub last_kick_index: usize,
}

impl ActivePiece {
    pub fn spawn(piece: Piece) -> Self {
        Self {
            piece,
            rot: Rotation::North,
            x: SPAWN_X,
            y: SPAWN_Y,
            last_was_rotation: false,
            last_kick_index: 0,
        }
    }

    pub fn placement(&self) -> Placement {
        Placement {
            piece: self.piece,
            rot: self.rot,
            x: self.x,
            y: self.y,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClearInfo {
    pub lines: u8,
    pub t_spin: TSpinKind,
    pub b2b: bool,
    pub combo: i32,
    pub perfect_clear: bool,
}

#[derive(Debug, Clone)]
struct GameSnapshot {
    board: Board,
    active: ActivePiece,
    hold: Option<Piece>,
    can_hold: bool,
    queue: VecDeque<Piece>,
    bag: BagGenerator,
    combo: i32,
    b2b_count: u32,
    pieces_placed: u32,
    lines_cleared: u32,
    game_over: bool,
    last_clear: Option<ClearInfo>,
}

#[derive(Debug, Clone)]
pub struct GameState {
    pub board: Board,
    pub active: ActivePiece,
    pub hold: Option<Piece>,
    pub can_hold: bool,
    queue: VecDeque<Piece>,
    bag: BagGenerator,
    pub combo: i32,
    pub b2b_count: u32,
    pub pieces_placed: u32,
    pub lines_cleared: u32,
    pub game_over: bool,
    pub last_clear: Option<ClearInfo>,
    undo_stack: Vec<GameSnapshot>,
}

impl GameState {
    pub fn new(seed: u64) -> Self {
        let mut bag = BagGenerator::new(seed);
        let mut queue = VecDeque::with_capacity(NEXT_QUEUE_LEN + 2);
        for _ in 0..=NEXT_QUEUE_LEN {
            queue.push_back(bag.next_piece());
        }
        let first = queue.pop_front().unwrap();
        let active = ActivePiece::spawn(first);

        Self {
            board: Board::new(),
            active,
            hold: None,
            can_hold: true,
            queue,
            bag,
            combo: -1,
            b2b_count: 0,
            pieces_placed: 0,
            lines_cleared: 0,
            game_over: false,
            last_clear: None,
            undo_stack: Vec::new(),
        }
    }

    pub fn reset(&mut self, seed: u64) {
        *self = Self::new(seed);
    }

    pub fn next_pieces(&self, count: usize) -> Vec<Piece> {
        self.queue.iter().take(count).copied().collect()
    }

    pub fn ghost_y(&self) -> i8 {
        self.board
            .hard_drop_y(self.active.piece, self.active.rot, self.active.x, self.active.y)
    }

    pub fn move_x(&mut self, dx: i8) -> bool {
        if self.game_over {
            return false;
        }
        let nx = self.active.x + dx;
        if !self.board.collides(self.active.piece, self.active.rot, nx, self.active.y) {
            self.active.x = nx;
            self.active.last_was_rotation = false;
            return true;
        }
        false
    }

    pub fn soft_drop(&mut self) -> bool {
        if self.game_over {
            return false;
        }
        let ny = self.active.y - 1;
        if !self.board.collides(self.active.piece, self.active.rot, self.active.x, ny) {
            self.active.y = ny;
            self.active.last_was_rotation = false;
            return true;
        }
        false
    }

    /// Instant soft drop (`SDF = ∞`): drops active piece to resting surface without locking.
    pub fn sonic_drop(&mut self) -> bool {
        if self.game_over {
            return false;
        }
        let gy = self.ghost_y();
        if gy != self.active.y {
            self.active.y = gy;
            self.active.last_was_rotation = false;
            return true;
        }
        false
    }

    pub fn rotate(&mut self, dir: RotateDir) -> bool {
        if self.game_over {
            return false;
        }
        let from = self.active.rot;
        let to = dir.apply(from);
        let kicks = kick_table(self.active.piece, from, to);
        for (idx, &(kx, ky)) in kicks.iter().enumerate() {
            let nx = self.active.x + kx;
            let ny = self.active.y + ky;
            if !self.board.collides(self.active.piece, to, nx, ny) {
                self.active.rot = to;
                self.active.x = nx;
                self.active.y = ny;
                self.active.last_was_rotation = true;
                self.active.last_kick_index = idx;
                return true;
            }
        }
        false
    }

    pub fn hold(&mut self) -> bool {
        if self.game_over || !self.can_hold {
            return false;
        }
        self.push_undo();
        let current = self.active.piece;
        let next = match self.hold.replace(current) {
            Some(held) => held,
            None => self.pop_next_piece(),
        };
        self.can_hold = false;
        self.spawn_piece(next);
        true
    }

    pub fn hard_drop(&mut self) -> Option<ClearInfo> {
        if self.game_over {
            return None;
        }
        self.push_undo();

        let drop_y = self.ghost_y();
        if drop_y != self.active.y {
            self.active.y = drop_y;
            self.active.last_was_rotation = false;
        }

        let t_spin = self.board.detect_t_spin(
            self.active.piece,
            self.active.rot,
            self.active.x,
            self.active.y,
            self.active.last_was_rotation,
            self.active.last_kick_index,
        );

        let lines = self.board.lock_piece(
            self.active.piece,
            self.active.rot,
            self.active.x,
            self.active.y,
        );
        self.pieces_placed += 1;
        self.lines_cleared += lines as u32;

        let perfect_clear = lines > 0 && self.board.is_empty();

        if lines > 0 {
            self.combo += 1;
            let is_difficult = lines == 4 || t_spin != TSpinKind::None;
            if is_difficult {
                self.b2b_count += 1;
            } else {
                self.b2b_count = 0;
            }
        } else {
            self.combo = -1;
        }

        let info = ClearInfo {
            lines,
            t_spin,
            b2b: self.b2b_count > 1 && (lines == 4 || t_spin != TSpinKind::None),
            combo: self.combo.max(0),
            perfect_clear,
        };
        self.last_clear = if lines > 0 || t_spin != TSpinKind::None {
            Some(info)
        } else {
            None
        };

        self.can_hold = true;
        let next = self.pop_next_piece();
        self.spawn_piece(next);

        Some(info)
    }

    pub fn undo(&mut self) -> bool {
        if let Some(snap) = self.undo_stack.pop() {
            self.board = snap.board;
            self.active = snap.active;
            self.hold = snap.hold;
            self.can_hold = snap.can_hold;
            self.queue = snap.queue;
            self.bag = snap.bag;
            self.combo = snap.combo;
            self.b2b_count = snap.b2b_count;
            self.pieces_placed = snap.pieces_placed;
            self.lines_cleared = snap.lines_cleared;
            self.game_over = snap.game_over;
            self.last_clear = snap.last_clear;
            return true;
        }
        false
    }

    fn pop_next_piece(&mut self) -> Piece {
        while self.queue.len() <= NEXT_QUEUE_LEN {
            self.queue.push_back(self.bag.next_piece());
        }
        self.queue.pop_front().unwrap()
    }

    fn spawn_piece(&mut self, piece: Piece) {
        let spawned = ActivePiece::spawn(piece);
        if self
            .board
            .collides(spawned.piece, spawned.rot, spawned.x, spawned.y)
        {
            self.game_over = true;
        }
        self.active = spawned;
    }

    fn push_undo(&mut self) {
        if self.undo_stack.len() >= MAX_UNDO_HISTORY {
            self.undo_stack.remove(0);
        }
        self.undo_stack.push(GameSnapshot {
            board: self.board.clone(),
            active: self.active,
            hold: self.hold,
            can_hold: self.can_hold,
            queue: self.queue.clone(),
            bag: self.bag.clone(),
            combo: self.combo,
            b2b_count: self.b2b_count,
            pieces_placed: self.pieces_placed,
            lines_cleared: self.lines_cleared,
            game_over: self.game_over,
            last_clear: self.last_clear,
        });
    }
}
