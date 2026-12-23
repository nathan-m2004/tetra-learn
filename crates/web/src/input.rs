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

#[derive(Debug, Default, Clone, Copy)]
pub struct StepEvents {
    pub moved: bool,
    pub should_lock: bool,
}

const LOCK_DELAY_MS: f64 = 500.0;
const MAX_LOCK_RESETS: u8 = 15;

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
    lock_elapsed: f64,
    lock_resets: u8,
}

impl InputState {
    pub fn reset_timers(&mut self) {
        self.das_elapsed = 0.0;
        self.arr_elapsed = 0.0;
        self.sd_elapsed = 0.0;
        self.gravity_elapsed = 0.0;
        self.lock_elapsed = 0.0;
        self.lock_resets = 0;
    }

    pub fn reset_piece_timers(&mut self) {
        self.gravity_elapsed = 0.0;
        self.lock_elapsed = 0.0;
        self.lock_resets = 0;
    }

    fn on_grounded_adjustment(&mut self, game: &GameState) {
        if game.active.y == game.ghost_y() && self.lock_resets < MAX_LOCK_RESETS {
            self.lock_elapsed = 0.0;
            self.lock_resets += 1;
        }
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
            if ev.moved {
                self.on_grounded_adjustment(game);
            }
            ev.consumed = true;
            return ev;
        }
        if code == b.right {
            self.right_held = true;
            self.active_dir = Some(HorizDir::Right);
            self.das_elapsed = 0.0;
            self.arr_elapsed = 0.0;
            ev.moved = game.move_x(1);
            if ev.moved {
                self.on_grounded_adjustment(game);
            }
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
            self.reset_piece_timers();
            ev.consumed = true;
            return ev;
        }
        if code == b.rot_cw {
            ev.rotated = game.rotate(RotateDir::Cw);
            if ev.rotated {
                self.on_grounded_adjustment(game);
            }
            ev.consumed = true;
            return ev;
        }
        if code == b.rot_ccw {
            ev.rotated = game.rotate(RotateDir::Ccw);
            if ev.rotated {
                self.on_grounded_adjustment(game);
            }
            ev.consumed = true;
            return ev;
        }
        if code == b.rot_180 {
            ev.rotated = game.rotate(RotateDir::Flip180);
            if ev.rotated {
                self.on_grounded_adjustment(game);
            }
            ev.consumed = true;
            return ev;
        }
        if code == b.hold {
            ev.held = game.hold();
            self.reset_piece_timers();
            ev.consumed = true;
            return ev;
        }
        if code == b.undo {
            game.undo();
            self.reset_piece_timers();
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

    /// Advances DAS/ARR, soft drop, and optional gravity + lock delay.
    pub fn step(&mut self, dt_ms: f64, handling: &HandlingConfig, game: &mut GameState) -> StepEvents {
        let mut events = StepEvents::default();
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
                        events.moved = true;
                    }
                } else {
                    self.arr_elapsed += dt_ms;
                    while self.arr_elapsed >= handling.arr_ms {
                        self.arr_elapsed -= handling.arr_ms;
                        if game.move_x(dx) {
                            events.moved = true;
                        } else {
                            break;
                        }
                    }
                }
                if events.moved {
                    self.on_grounded_adjustment(game);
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

        // Optional gravity + standard 500ms lock delay
        if handling.gravity_enabled && !game.game_over {
            let grav_interval = handling.gravity_ms.clamp(50.0, 2000.0);
            if game.active.y > game.ghost_y() {
                self.lock_elapsed = 0.0;
                self.gravity_elapsed += dt_ms;
                while self.gravity_elapsed >= grav_interval {
                    self.gravity_elapsed -= grav_interval;
                    if !game.soft_drop() {
                        break;
                    }
                }
            } else {
                self.gravity_elapsed = 0.0;
                self.lock_elapsed += dt_ms;
                if self.lock_elapsed >= LOCK_DELAY_MS {
                    self.reset_piece_timers();
                    events.should_lock = true;
                }
            }
        } else {
            self.gravity_elapsed = 0.0;
            self.lock_elapsed = 0.0;
        }

        events
    }
}
