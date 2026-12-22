pub mod eval;
pub mod movegen;
pub mod search;

pub use eval::{clear_score, evaluate, extract_features, lock_rows, BoardFeatures};
pub use movegen::{generate_moves, CandidateMove};
pub use search::best_move;

use crate::piece::Placement;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MidgameStyle {
    Off,
    TSpinFreestyle,
    Lst73,
    Downstack,
}

impl MidgameStyle {
    pub const fn as_str(self) -> &'static str {
        match self {
            MidgameStyle::Off => "off",
            MidgameStyle::TSpinFreestyle => "tspin",
            MidgameStyle::Lst73 => "lst",
            MidgameStyle::Downstack => "downstack",
        }
    }

    pub fn parse(s: &str) -> Self {
        match s {
            "off" => MidgameStyle::Off,
            "lst" => MidgameStyle::Lst73,
            "downstack" => MidgameStyle::Downstack,
            _ => MidgameStyle::TSpinFreestyle,
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            MidgameStyle::Off => "Free Play",
            MidgameStyle::TSpinFreestyle => "T-Spin",
            MidgameStyle::Lst73 => "LST 7-3",
            MidgameStyle::Downstack => "Downstack",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SolverConfig {
    pub beam_width: usize,
    pub depth: usize,
}

impl Default for SolverConfig {
    fn default() -> Self {
        Self {
            beam_width: 24,
            depth: 4,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SolverSuggestion {
    pub target: Placement,
    pub should_hold: bool,
    pub score: i32,
}
