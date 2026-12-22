use tetra_core::Piece;
use wasm_bindgen::JsCast;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ColorTheme {
    #[default]
    Midnight,
    Oled,
    Nord,
    Dracula,
    Light,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ThemeColors {
    pub page_bg: &'static str,
    pub canvas_bg: &'static str,
    pub board_bg: &'static str,
    pub panel_bg: &'static str,
    pub grid: &'static str,
    pub border: &'static str,
    pub text: &'static str,
    pub muted: &'static str,
    pub accent: &'static str,
}

impl ColorTheme {
    pub const fn as_str(&self) -> &'static str {
        match self {
            ColorTheme::Midnight => "midnight",
            ColorTheme::Oled => "oled",
            ColorTheme::Nord => "nord",
            ColorTheme::Dracula => "dracula",
            ColorTheme::Light => "light",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "midnight" => Some(ColorTheme::Midnight),
            "oled" => Some(ColorTheme::Oled),
            "nord" => Some(ColorTheme::Nord),
            "dracula" => Some(ColorTheme::Dracula),
            "light" => Some(ColorTheme::Light),
            _ => None,
        }
    }

    pub const fn colors(self) -> ThemeColors {
        match self {
            ColorTheme::Midnight => ThemeColors {
                page_bg: "#0b0f17",
                canvas_bg: "#0f172a",
                board_bg: "#090d16",
                panel_bg: "#131c2e",
                grid: "#1e293b",
                border: "#334155",
                text: "#e2e8f0",
                muted: "#94a3b8",
                accent: "#38bdf8",
            },
            ColorTheme::Oled => ThemeColors {
                page_bg: "#000000",
                canvas_bg: "#000000",
                board_bg: "#000000",
                panel_bg: "#0a0a0a",
                grid: "#171717",
                border: "#262626",
                text: "#f8fafc",
                muted: "#a3a3a3",
                accent: "#38bdf8",
            },
            ColorTheme::Nord => ThemeColors {
                page_bg: "#2e3440",
                canvas_bg: "#3b4252",
                board_bg: "#272c36",
                panel_bg: "#3b4252",
                grid: "#434c5e",
                border: "#4c566a",
                text: "#eceff4",
                muted: "#d8dee9",
                accent: "#88c0d0",
            },
            ColorTheme::Dracula => ThemeColors {
                page_bg: "#1e1f29",
                canvas_bg: "#282a36",
                board_bg: "#21222c",
                panel_bg: "#282a36",
                grid: "#383a59",
                border: "#44475a",
                text: "#f8f8f2",
                muted: "#6272a4",
                accent: "#bd93f9",
            },
            ColorTheme::Light => ThemeColors {
                page_bg: "#f1f5f9",
                canvas_bg: "#ffffff",
                board_bg: "#f8fafc",
                panel_bg: "#ffffff",
                grid: "#e2e8f0",
                border: "#cbd5e1",
                text: "#0f172a",
                muted: "#64748b",
                accent: "#0284c7",
            },
        }
    }
}

pub fn apply_theme_to_dom(doc: &web_sys::Document, theme: ColorTheme) {
    let colors = theme.colors();
    if let Some(root) = doc.document_element() {
        if let Ok(html) = root.dyn_into::<web_sys::HtmlElement>() {
            let style = html.style();
            let _ = style.set_property("--bg", colors.page_bg);
            let _ = style.set_property("--surface", colors.panel_bg);
            let _ = style.set_property("--border", colors.border);
            let _ = style.set_property("--text", colors.text);
            let _ = style.set_property("--muted", colors.muted);
            let _ = style.set_property("--accent", colors.accent);
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BlockSkin {
    #[default]
    Bevel,
    Flat,
    Neon,
    Glossy,
}

impl BlockSkin {
    pub const fn as_str(&self) -> &'static str {
        match self {
            BlockSkin::Bevel => "bevel",
            BlockSkin::Flat => "flat",
            BlockSkin::Neon => "neon",
            BlockSkin::Glossy => "glossy",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "bevel" => Some(BlockSkin::Bevel),
            "flat" => Some(BlockSkin::Flat),
            "neon" => Some(BlockSkin::Neon),
            "glossy" => Some(BlockSkin::Glossy),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PiecePalette {
    #[default]
    Guideline,
    Pastel,
    HighContrast,
    Mono,
}

impl PiecePalette {
    pub const fn as_str(&self) -> &'static str {
        match self {
            PiecePalette::Guideline => "guideline",
            PiecePalette::Pastel => "pastel",
            PiecePalette::HighContrast => "high_contrast",
            PiecePalette::Mono => "mono",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "guideline" => Some(PiecePalette::Guideline),
            "pastel" => Some(PiecePalette::Pastel),
            "high_contrast" => Some(PiecePalette::HighContrast),
            "mono" => Some(PiecePalette::Mono),
            _ => None,
        }
    }

    pub const fn color_for(self, piece: Piece) -> &'static str {
        match self {
            PiecePalette::Guideline => match piece {
                Piece::I => "#38bdf8",
                Piece::O => "#facc15",
                Piece::T => "#c084fc",
                Piece::S => "#4ade80",
                Piece::Z => "#f87171",
                Piece::J => "#60a5fa",
                Piece::L => "#fb923c",
            },
            PiecePalette::Pastel => match piece {
                Piece::I => "#7dd3fc",
                Piece::O => "#fde047",
                Piece::T => "#d8b4fe",
                Piece::S => "#86efac",
                Piece::Z => "#fca5a5",
                Piece::J => "#93c5fd",
                Piece::L => "#fdba74",
            },
            PiecePalette::HighContrast => match piece {
                Piece::I => "#00e5ff",
                Piece::O => "#ffd600",
                Piece::T => "#e040fb",
                Piece::S => "#00e676",
                Piece::Z => "#ff1744",
                Piece::J => "#2979ff",
                Piece::L => "#ff9100",
            },
            PiecePalette::Mono => match piece {
                Piece::I => "#f8fafc",
                Piece::O => "#e2e8f0",
                Piece::T => "#cbd5e1",
                Piece::S => "#94a3b8",
                Piece::Z => "#64748b",
                Piece::J => "#cbd5e1",
                Piece::L => "#e2e8f0",
            },
        }
    }
}
