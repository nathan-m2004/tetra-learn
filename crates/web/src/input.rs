use tetra_core::{GameState, RotateDir};

use crate::config::{AppConfig, HandlingConfig};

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

    /// Handles a non-repeating `keydown` event. Returns `true` if the key was consumed.
    pub fn on_key_down(&mut self, code: &str, cfg: &AppConfig, game: &mut GameState, seed: u64) -> bool {
        let b = &cfg.binds;
        if code == b.left {
            self.left_held = true;
            self.active_dir = Some(HorizDir::Left);
            self.das_elapsed = 0.0;
            self.arr_elapsed = 0.0;
            game.move_x(-1);
            return true;
        }
        if code == b.right {
            self.right_held = true;
            self.active_dir = Some(HorizDir::Right);
            self.das_elapsed = 0.0;
            self.arr_elapsed = 0.0;
            game.move_x(1);
            return true;
        }
        if code == b.soft_drop {
            self.soft_drop_held = true;
            self.sd_elapsed = 0.0;
            if cfg.handling.sdf <= 0.0 {
                game.sonic_drop();
            } else {
                game.soft_drop();
            }
            return true;
        }
        if code == b.hard_drop {
            game.hard_drop();
            self.gravity_elapsed = 0.0;
            return true;
        }
        if code == b.rot_cw {
            game.rotate(RotateDir::Cw);
            return true;
        }
        if code == b.rot_ccw {
            game.rotate(RotateDir::Ccw);
            return true;
        }
        if code == b.rot_180 {
            game.rotate(RotateDir::Flip180);
            return true;
        }
        if code == b.hold {
            game.hold();
            self.gravity_elapsed = 0.0;
            return true;
        }
        if code == b.undo {
            game.undo();
            self.gravity_elapsed = 0.0;
            return true;
        }
        if code == b.reset {
            game.reset(seed);
            self.reset_timers();
            return true;
        }
        false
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

    pub fn step(&mut self, dt_ms: f64, handling: &HandlingConfig, game: &mut GameState) {
        // Horizontal DAS / ARR
        if let Some(dir) = self.active_dir {
            let dx = match dir {
                HorizDir::Left => -1,
                HorizDir::Right => 1,
            };
            self.das_elapsed += dt_ms;
            if self.das_elapsed >= handling.das_ms {
                if handling.arr_ms <= 0.0 {
                    while game.move_x(dx) {}
                } else {
                    self.arr_elapsed += dt_ms;
                    while self.arr_elapsed >= handling.arr_ms {
                        self.arr_elapsed -= handling.arr_ms;
                        if !game.move_x(dx) {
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
    }
}
