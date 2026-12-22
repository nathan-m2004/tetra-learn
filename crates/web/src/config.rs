use tetra_core::{BagMode, MidgameStyle, OpenerId};
use web_sys::window;

const STORAGE_KEY: &str = "tetra_learn_config_v1";

#[derive(Debug, Clone)]
pub struct HandlingConfig {
    /// Delayed Auto Shift in milliseconds.
    pub das_ms: f64,
    /// Auto Repeat Rate in milliseconds (`0.0` = instant wall shift).
    pub arr_ms: f64,
    /// Soft Drop Factor (`0.0` = infinite / instant sonic drop; otherwise cells/sec).
    pub sdf: f64,
    /// Gravity enabled toggle (off by default in training mode).
    pub gravity_enabled: bool,
}

impl Default for HandlingConfig {
    fn default() -> Self {
        Self {
            das_ms: 133.0,
            arr_ms: 10.0,
            sdf: 0.0,
            gravity_enabled: false,
        }
    }
}

#[derive(Debug, Clone)]
pub struct KeyBinds {
    pub left: String,
    pub right: String,
    pub soft_drop: String,
    pub hard_drop: String,
    pub rot_cw: String,
    pub rot_ccw: String,
    pub rot_180: String,
    pub hold: String,
    pub undo: String,
    pub reset: String,
}

impl Default for KeyBinds {
    fn default() -> Self {
        Self {
            left: "ArrowLeft".into(),
            right: "ArrowRight".into(),
            soft_drop: "ArrowDown".into(),
            hard_drop: "Space".into(),
            rot_cw: "ArrowUp".into(),
            rot_ccw: "KeyZ".into(),
            rot_180: "KeyA".into(),
            hold: "KeyC".into(),
            undo: "Backspace".into(),
            reset: "KeyR".into(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct AppConfig {
    pub handling: HandlingConfig,
    pub binds: KeyBinds,
    pub opener_id: OpenerId,
    pub bag_mode: BagMode,
    pub midgame_style: MidgameStyle,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            handling: HandlingConfig::default(),
            binds: KeyBinds::default(),
            opener_id: OpenerId::Tki3,
            bag_mode: BagMode::ValidForOpener,
            midgame_style: MidgameStyle::TSpinFreestyle,
        }
    }
}

impl AppConfig {
    pub fn load() -> Self {
        let mut cfg = Self::default();
        let Some(storage) = window().and_then(|w| w.local_storage().ok().flatten()) else {
            return cfg;
        };
        let Ok(Some(raw)) = storage.get_item(STORAGE_KEY) else {
            return cfg;
        };

        for line in raw.lines() {
            let Some((k, v)) = line.split_once('=') else {
                continue;
            };
            match k {
                "das_ms" => {
                    if let Ok(n) = v.parse::<f64>() {
                        cfg.handling.das_ms = n.clamp(0.0, 500.0);
                    }
                }
                "arr_ms" => {
                    if let Ok(n) = v.parse::<f64>() {
                        cfg.handling.arr_ms = n.clamp(0.0, 200.0);
                    }
                }
                "sdf" => {
                    if let Ok(n) = v.parse::<f64>() {
                        cfg.handling.sdf = n.clamp(0.0, 60.0);
                    }
                }
                "gravity" => cfg.handling.gravity_enabled = v == "1",
                "opener_id" => cfg.opener_id = OpenerId::from_str(v),
                "bag_mode" => cfg.bag_mode = BagMode::from_str(v),
                "midgame_style" => cfg.midgame_style = MidgameStyle::parse(v),
                "left" => cfg.binds.left = v.into(),
                "right" => cfg.binds.right = v.into(),
                "soft_drop" => cfg.binds.soft_drop = v.into(),
                "hard_drop" => cfg.binds.hard_drop = v.into(),
                "rot_cw" => cfg.binds.rot_cw = v.into(),
                "rot_ccw" => cfg.binds.rot_ccw = v.into(),
                "rot_180" => cfg.binds.rot_180 = v.into(),
                "hold" => cfg.binds.hold = v.into(),
                "undo" => cfg.binds.undo = v.into(),
                "reset" => cfg.binds.reset = v.into(),
                _ => {}
            }
        }
        cfg
    }

    pub fn save(&self) {
        let Some(storage) = window().and_then(|w| w.local_storage().ok().flatten()) else {
            return;
        };
        let data = format!(
            "das_ms={}\narr_ms={}\nsdf={}\ngravity={}\nopener_id={}\nbag_mode={}\nmidgame_style={}\nleft={}\nright={}\nsoft_drop={}\nhard_drop={}\nrot_cw={}\nrot_ccw={}\nrot_180={}\nhold={}\nundo={}\nreset={}",
            self.handling.das_ms,
            self.handling.arr_ms,
            self.handling.sdf,
            if self.handling.gravity_enabled { "1" } else { "0" },
            self.opener_id.as_str(),
            self.bag_mode.as_str(),
            self.midgame_style.as_str(),
            self.binds.left,
            self.binds.right,
            self.binds.soft_drop,
            self.binds.hard_drop,
            self.binds.rot_cw,
            self.binds.rot_ccw,
            self.binds.rot_180,
            self.binds.hold,
            self.binds.undo,
            self.binds.reset,
        );
        let _ = storage.set_item(STORAGE_KEY, &data);
    }
}
