use tetra_core::{ClearInfo, GameState, RotateDir};

use crate::config::{AppConfig, HandlingConfig};

#[derive(Debug, Default, Clone, Copy)]
pub struct InputEvents {
    pub consumed: bool,
    pub moved: bool,
    pub rotated: bool,
    pub held: bool,
    pub hard_dropped: bool,
    pub clear: Option<ClearInfo>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum HorizDir {
    Left,
    Right,
}

#[derive(Debug, Default)]
pub struct InputState {
    left_held: bool,
    right_held: bool,
    active_dir: Option<HorizDir>,
    das_elapsed: f64,
    arr_elapsed: f64,
    soft_drop_held: bool,
    sd_elapsed: f64,
    gravity_elapsed: f64,
}

impl InputState {
    pub fn reset_timers(&mut self) {
        self.das_elapsed = 0.0;
        self.arr_elapsed = 0.0;
        self.sd_elapsed = 0.0;
        self.gravity_elapsed = 0.0;
    }

    pub fn clear_held(&mut self) {
        self.left_held = false;
        self.right_held = false;
        self.active_dir = None;
        self.soft_drop_held = false;
        self.reset_timers();
    }

    /// Handles a non-repeating `keydown` event.
    pub fn on_key_down(
        &mut self,
        code: &str,
        cfg: &AppConfig,
        game: &mut GameState,
        seed: u64,
    ) -> InputEvents {
        let mut ev = InputEvents::default();
        let b = &cfg.binds;
        if code == b.left {
            self.left_held = true;
            self.active_dir = Some(HorizDir::Left);
            self.das_elapsed = 0.0;
            self.arr_elapsed = 0.0;
            ev.moved = game.move_x(-1);
            ev.consumed = true;
            return ev;
        }
        if code == b.right {
            self.right_held = true;
            self.active_dir = Some(HorizDir::Right);
            self.das_elapsed = 0.0;
            self.arr_elapsed = 0.0;
            ev.moved = game.move_x(1);
            ev.consumed = true;
            return ev;
        }
        if code == b.soft_drop {
            self.soft_drop_held = true;
            self.sd_elapsed = 0.0;
            if cfg.handling.sdf <= 0.0 {
                game.sonic_drop();
            } else {
                game.soft_drop();
            }
            ev.consumed = true;
            return ev;
        }
        if code == b.hard_drop {
            let prev_pieces = game.pieces_placed;
            ev.clear = game.hard_drop();
            ev.hard_dropped = game.pieces_placed > prev_pieces;
            self.gravity_elapsed = 0.0;
            ev.consumed = true;
            return ev;
        }
        if code == b.rot_cw {
            ev.rotated = game.rotate(RotateDir::Cw);
            ev.consumed = true;
            return ev;
        }
        if code == b.rot_ccw {
            ev.rotated = game.rotate(RotateDir::Ccw);
            ev.consumed = true;
            return ev;
        }
        if code == b.rot_180 {
            ev.rotated = game.rotate(RotateDir::Flip180);
            ev.consumed = true;
            return ev;
        }
        if code == b.hold {
            ev.held = game.hold();
            self.gravity_elapsed = 0.0;
            ev.consumed = true;
            return ev;
        }
        if code == b.undo {
            game.undo();
            self.gravity_elapsed = 0.0;
            ev.consumed = true;
            return ev;
        }
        if code == b.reset {
            game.reset(seed);
            self.reset_timers();
            ev.consumed = true;
            return ev;
        }
        ev
    }

    pub fn on_key_up(&mut self, code: &str, cfg: &AppConfig) {
        let b = &cfg.binds;
        if code == b.left {
            self.left_held = false;
            if self.active_dir == Some(HorizDir::Left) {
                self.active_dir = if self.right_held {
                    Some(HorizDir::Right)
                } else {
                    None
                };
                self.das_elapsed = 0.0;
                self.arr_elapsed = 0.0;
            }
        } else if code == b.right {
            self.right_held = false;
            if self.active_dir == Some(HorizDir::Right) {
                self.active_dir = if self.left_held {
                    Some(HorizDir::Left)
                } else {
                    None
                };
                self.das_elapsed = 0.0;
                self.arr_elapsed = 0.0;
            }
        } else if code == b.soft_drop {
            self.soft_drop_held = false;
            self.sd_elapsed = 0.0;
        }
    }

    /// Advances DAS/ARR, soft drop, and optional gravity. Returns `true` if horizontal movement occurred.
    pub fn step(&mut self, dt_ms: f64, handling: &HandlingConfig, game: &mut GameState) -> bool {
        let mut moved = false;
        // Horizontal DAS / ARR
        if let Some(dir) = self.active_dir {
            let dx = match dir {
                HorizDir::Left => -1,
                HorizDir::Right => 1,
            };
            self.das_elapsed += dt_ms;
            if self.das_elapsed >= handling.das_ms {
                if handling.arr_ms <= 0.0 {
                    while game.move_x(dx) {
                        moved = true;
                    }
                } else {
                    self.arr_elapsed += dt_ms;
                    while self.arr_elapsed >= handling.arr_ms {
                        self.arr_elapsed -= handling.arr_ms;
                        if game.move_x(dx) {
                            moved = true;
                        } else {
                            break;
                        }
                    }
                }
            }
        }

        // Soft drop
        if self.soft_drop_held {
            if handling.sdf <= 0.0 {
                game.sonic_drop();
            } else {
                let interval_ms = 1000.0 / handling.sdf.max(1.0);
                self.sd_elapsed += dt_ms;
                while self.sd_elapsed >= interval_ms {
                    self.sd_elapsed -= interval_ms;
                    if !game.soft_drop() {
                        break;
                    }
                }
            }
        }

        // Optional gravity (~1 cell / 700ms)
        if handling.gravity_enabled && !game.game_over {
            self.gravity_elapsed += dt_ms;
            while self.gravity_elapsed >= 700.0 {
                self.gravity_elapsed -= 700.0;
                game.soft_drop();
            }
        }

        moved
    }
}
