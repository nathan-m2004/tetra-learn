use tetra_core::{BagMode, MidgameStyle, OpenerId};
use web_sys::window;

use crate::theme::{BlockSkin, ColorTheme, PiecePalette};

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
    /// Gravity drop interval in milliseconds per cell (`50.0..=2000.0`).
    pub gravity_ms: f64,
}

impl Default for HandlingConfig {
    fn default() -> Self {
        Self {
            das_ms: 133.0,
            arr_ms: 10.0,
            sdf: 0.0,
            gravity_enabled: false,
            gravity_ms: 700.0,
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrainingMode {
    Guided,      // Ghost alvo sempre visível (padrão)
    HintOnError, // Ghost oculto até errar uma peça (reaparece até acertar novamente)
    Test,        // Ghost e alerta HOLD sempre ocultos (mede memória muscular pura)
}

impl TrainingMode {
    pub const fn as_str(self) -> &'static str {
        match self {
            TrainingMode::Guided => "guided",
            TrainingMode::HintOnError => "hint_on_error",
            TrainingMode::Test => "test",
        }
    }

    pub fn parse(s: &str) -> Self {
        match s {
            "hint_on_error" => TrainingMode::HintOnError,
            "test" => TrainingMode::Test,
            _ => TrainingMode::Guided,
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
    pub training_mode: TrainingMode,
    pub strict_mode: bool,
    pub theme: ColorTheme,
    pub skin: BlockSkin,
    pub palette: PiecePalette,
    pub grid_opacity: f64,
    pub target_ghost_opacity: f64,
    pub board_scale: f64,
    pub ui_scale: f64,
    pub next_count: usize,
    pub zen_mode: bool,
    pub sfx_enabled: bool,
    pub sfx_volume: f64,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            handling: HandlingConfig::default(),
            binds: KeyBinds::default(),
            opener_id: OpenerId::Tki3,
            bag_mode: BagMode::ValidForOpener,
            midgame_style: MidgameStyle::TSpinFreestyle,
            training_mode: TrainingMode::Guided,
            strict_mode: false,
            theme: ColorTheme::Midnight,
            skin: BlockSkin::Bevel,
            palette: PiecePalette::Guideline,
            grid_opacity: 0.35,
            target_ghost_opacity: 0.24,
            board_scale: 1.15,
            ui_scale: 1.15,
            next_count: 5,
            zen_mode: false,
            sfx_enabled: true,
            sfx_volume: 0.45,
        }
    }
}

impl AppConfig {
    pub fn load() -> Self {
        let Some(storage) = window().and_then(|w| w.local_storage().ok().flatten()) else {
            return Self::default();
        };
        let Ok(Some(raw)) = storage.get_item(STORAGE_KEY) else {
            return Self::default();
        };
        Self::parse_from(&raw)
    }

    pub fn save(&self) {
        let Some(storage) = window().and_then(|w| w.local_storage().ok().flatten()) else {
            return;
        };
        let data = self.serialize_with_sep('\n');
        let _ = storage.set_item(STORAGE_KEY, &data);
    }

    pub fn parse_from(raw: &str) -> Self {
        let mut cfg = Self::default();
        for entry in raw.split(['\n', ';']) {
            let entry = entry.trim();
            let Some((k, v)) = entry.split_once('=') else {
                continue;
            };
            let k = k.trim();
            let v = v.trim();
            match k {
                "das_ms" => {
                    if let Ok(n) = v.parse::<f64>() {
                        if n.is_finite() {
                            cfg.handling.das_ms = n.clamp(0.0, 500.0);
                        }
                    }
                }
                "arr_ms" => {
                    if let Ok(n) = v.parse::<f64>() {
                        if n.is_finite() {
                            cfg.handling.arr_ms = n.clamp(0.0, 200.0);
                        }
                    }
                }
                "sdf" => {
                    if let Ok(n) = v.parse::<f64>() {
                        if n.is_finite() {
                            cfg.handling.sdf = n.clamp(0.0, 60.0);
                        }
                    }
                }
                "gravity" => cfg.handling.gravity_enabled = v == "1",
                "gravity_ms" => {
                    if let Ok(n) = v.parse::<f64>() {
                        if n.is_finite() {
                            cfg.handling.gravity_ms = n.clamp(50.0, 2000.0);
                        }
                    }
                }
                "opener_id" => cfg.opener_id = OpenerId::from_str(v),
                "bag_mode" => cfg.bag_mode = BagMode::from_str(v),
                "midgame_style" => cfg.midgame_style = MidgameStyle::parse(v),
                "training_mode" => cfg.training_mode = TrainingMode::parse(v),
                "strict_mode" => cfg.strict_mode = v == "1",
                "theme" => {
                    if let Some(theme) = ColorTheme::parse(v) {
                        cfg.theme = theme;
                    }
                }
                "skin" => {
                    if let Some(skin) = BlockSkin::parse(v) {
                        cfg.skin = skin;
                    }
                }
                "palette" => {
                    if let Some(palette) = PiecePalette::parse(v) {
                        cfg.palette = palette;
                    }
                }
                "grid_opacity" => {
                    if let Ok(n) = v.parse::<f64>() {
                        if n.is_finite() {
                            cfg.grid_opacity = n.clamp(0.0, 1.0);
                        }
                    }
                }
                "target_ghost_opacity" => {
                    if let Ok(n) = v.parse::<f64>() {
                        if n.is_finite() {
                            cfg.target_ghost_opacity = n.clamp(0.10, 0.80);
                        }
                    }
                }
                "board_scale" => {
                    if let Ok(n) = v.parse::<f64>() {
                        if n.is_finite() {
                            cfg.board_scale = n.clamp(0.75, 2.00);
                        }
                    }
                }
                "ui_scale" => {
                    if let Ok(n) = v.parse::<f64>() {
                        if n.is_finite() {
                            cfg.ui_scale = n.clamp(0.85, 1.60);
                        }
                    }
                }
                "next_count" => {
                    if let Ok(n) = v.parse::<usize>() {
                        cfg.next_count = n.clamp(1, 5);
                    }
                }
                "zen_mode" => cfg.zen_mode = v == "1",
                "sfx_enabled" => cfg.sfx_enabled = v == "1",
                "sfx_volume" => {
                    if let Ok(n) = v.parse::<f64>() {
                        if n.is_finite() {
                            cfg.sfx_volume = n.clamp(0.0, 1.0);
                        }
                    }
                }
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

    pub fn serialize_with_sep(&self, sep: char) -> String {
        let fields = [
            format!("das_ms={}", self.handling.das_ms),
            format!("arr_ms={}", self.handling.arr_ms),
            format!("sdf={}", self.handling.sdf),
            format!("gravity={}", if self.handling.gravity_enabled { "1" } else { "0" }),
            format!("gravity_ms={}", self.handling.gravity_ms),
            format!("opener_id={}", self.opener_id.as_str()),
            format!("bag_mode={}", self.bag_mode.as_str()),
            format!("midgame_style={}", self.midgame_style.as_str()),
            format!("training_mode={}", self.training_mode.as_str()),
            format!("strict_mode={}", if self.strict_mode { "1" } else { "0" }),
            format!("theme={}", self.theme.as_str()),
            format!("skin={}", self.skin.as_str()),
            format!("palette={}", self.palette.as_str()),
            format!("grid_opacity={}", self.grid_opacity),
            format!("target_ghost_opacity={}", self.target_ghost_opacity),
            format!("board_scale={}", self.board_scale),
            format!("ui_scale={}", self.ui_scale),
            format!("next_count={}", self.next_count),
            format!("zen_mode={}", if self.zen_mode { "1" } else { "0" }),
            format!("sfx_enabled={}", if self.sfx_enabled { "1" } else { "0" }),
            format!("sfx_volume={}", self.sfx_volume),
            format!("left={}", self.binds.left),
            format!("right={}", self.binds.right),
            format!("soft_drop={}", self.binds.soft_drop),
            format!("hard_drop={}", self.binds.hard_drop),
            format!("rot_cw={}", self.binds.rot_cw),
            format!("rot_ccw={}", self.binds.rot_ccw),
            format!("rot_180={}", self.binds.rot_180),
            format!("hold={}", self.binds.hold),
            format!("undo={}", self.binds.undo),
            format!("reset={}", self.binds.reset),
        ];
        let mut sep_buf = [0u8; 4];
        let sep_str = sep.encode_utf8(&mut sep_buf);
        fields.join(sep_str)
    }
}
