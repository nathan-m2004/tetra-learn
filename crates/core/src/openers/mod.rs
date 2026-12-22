pub mod mko;
pub mod pco;
pub mod tki3;

use crate::piece::{Piece, Placement};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum OpenerId {
    None,
    Tki3,
    Mko,
    Pco,
}

impl OpenerId {
    pub const fn as_str(self) -> &'static str {
        match self {
            OpenerId::None => "none",
            OpenerId::Tki3 => "tki3",
            OpenerId::Mko => "mko",
            OpenerId::Pco => "pco",
        }
    }

    #[allow(clippy::should_implement_trait)]
    pub fn from_str(s: &str) -> Self {
        match s {
            "tki3" => OpenerId::Tki3,
            "mko" => OpenerId::Mko,
            "pco" => OpenerId::Pco,
            _ => OpenerId::None,
        }
    }

    pub fn variations(self) -> &'static [OpenerVariation] {
        match self {
            OpenerId::None => &[],
            OpenerId::Tki3 => tki3::VARIATIONS,
            OpenerId::Mko => mko::VARIATIONS,
            OpenerId::Pco => pco::VARIATIONS,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BagMode {
    ValidForOpener,
    Random,
}

impl BagMode {
    pub const fn as_str(self) -> &'static str {
        match self {
            BagMode::ValidForOpener => "valid",
            BagMode::Random => "random",
        }
    }

    #[allow(clippy::should_implement_trait)]
    pub fn from_str(s: &str) -> Self {
        match s {
            "random" => BagMode::Random,
            _ => BagMode::ValidForOpener,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OpenerHint {
    pub target: Placement,
    pub should_hold: bool,
    pub label: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OpenerSlot {
    pub placement: Placement,
    /// Bitmask of slot indices (`0..7`) that must be placed before this slot.
    pub requires_mask: u8,
    /// True for the final/finisher piece (e.g. T in TSD).
    pub is_finisher: bool,
}

impl OpenerSlot {
    pub const fn new(placement: Placement, requires_mask: u8, is_finisher: bool) -> Self {
        Self {
            placement,
            requires_mask,
            is_finisher,
        }
    }

    #[inline]
    pub const fn resolved_placement(self, mirrored: bool) -> Placement {
        if mirrored {
            self.placement.mirror()
        } else {
            self.placement
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct OpenerVariation {
    pub id: OpenerId,
    pub name: &'static str,
    pub slots: [OpenerSlot; 7],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LockOutcome {
    Inactive,
    Hit,
    Completed,
    Miss,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpenerTracker {
    pub opener: OpenerId,
    pub variation_index: Option<usize>,
    pub mirrored: bool,
    pub placed_mask: u8,
    pub active: bool,
    pub completed: bool,
}

impl OpenerTracker {
    pub fn inactive(opener: OpenerId) -> Self {
        Self {
            opener,
            variation_index: None,
            mirrored: false,
            placed_mask: 0,
            active: false,
            completed: false,
        }
    }

    pub fn new(opener: OpenerId, first_bag: &[Piece; 7]) -> Self {
        if opener == OpenerId::None {
            return Self::inactive(opener);
        }
        let vars = opener.variations();
        for (idx, var) in vars.iter().enumerate() {
            for &mirrored in &[false, true] {
                if can_solve_variation(var, mirrored, first_bag) {
                    return Self {
                        opener,
                        variation_index: Some(idx),
                        mirrored,
                        placed_mask: 0,
                        active: true,
                        completed: false,
                    };
                }
            }
        }
        Self::inactive(opener)
    }

    pub fn is_bag_valid(opener: OpenerId, bag: &[Piece; 7]) -> bool {
        if opener == OpenerId::None {
            return true;
        }
        for var in opener.variations() {
            if can_solve_variation(var, false, bag) || can_solve_variation(var, true, bag) {
                return true;
            }
        }
        false
    }

    pub fn variation(&self) -> Option<&'static OpenerVariation> {
        let idx = self.variation_index?;
        self.opener.variations().get(idx)
    }

    pub fn phase_label(&self) -> &'static str {
        if self.opener == OpenerId::None {
            return "Free Play";
        }
        if self.completed {
            return "Opener Complete";
        }
        if self.active {
            if let Some(var) = self.variation() {
                return var.name;
            }
        }
        "Off-Book (Free Play)"
    }

    pub fn current_hint(
        &self,
        active: Piece,
        hold: Option<Piece>,
        next_queue: &[Piece],
        can_hold: bool,
    ) -> Option<OpenerHint> {
        if !self.active {
            return None;
        }
        let var = self.variation()?;

        // Check if active piece fits an unlocked slot AND leaves the rest of the bag solvable
        let active_slot = find_ready_slot(var, self.mirrored, self.placed_mask, active);
        let remaining_after_active = remaining_bag_slice(next_queue, self.placed_mask, hold);

        if let Some((slot_idx, target)) = active_slot {
            let next_mask = self.placed_mask | (1 << slot_idx);
            if can_finish_from(var, self.mirrored, next_mask, hold, &remaining_after_active) {
                return Some(OpenerHint {
                    target,
                    should_hold: false,
                    label: var.name,
                });
            }
        }

        // Otherwise check if holding is allowed and leads to a valid move or solvable state
        if can_hold {
            let (swapped_active, new_hold, after_hold_rem) = match hold {
                Some(h) => (h, Some(active), remaining_after_active.clone()),
                None => {
                    let &first_next = next_queue.first()?;
                    let rem = if remaining_after_active.len() > 1 {
                        remaining_after_active[1..].to_vec()
                    } else {
                        Vec::new()
                    };
                    (first_next, Some(active), rem)
                }
            };

            if let Some((slot_idx, target)) =
                find_ready_slot(var, self.mirrored, self.placed_mask, swapped_active)
            {
                let next_mask = self.placed_mask | (1 << slot_idx);
                if can_finish_from(var, self.mirrored, next_mask, new_hold, &after_hold_rem) {
                    return Some(OpenerHint {
                        target,
                        should_hold: true,
                        label: var.name,
                    });
                }
            }

            // Fallback: if active couldn't be placed at all, recommend hold if swapped_active has a ready slot
            if let Some((_, target)) =
                find_ready_slot(var, self.mirrored, self.placed_mask, swapped_active)
            {
                return Some(OpenerHint {
                    target,
                    should_hold: true,
                    label: var.name,
                });
            }
        }

        // Last resort: if active has a ready slot (even if lookahead didn't match due to bag 2), show it
        if let Some((_, target)) = active_slot {
            return Some(OpenerHint {
                target,
                should_hold: false,
                label: var.name,
            });
        }

        None
    }

    pub fn on_piece_locked(&mut self, placed: Placement) -> LockOutcome {
        if !self.active {
            return LockOutcome::Inactive;
        }
        let Some(var) = self.variation() else {
            self.active = false;
            return LockOutcome::Inactive;
        };

        for (i, slot) in var.slots.iter().enumerate() {
            let bit = 1u8 << i;
            if (self.placed_mask & bit) != 0 {
                continue;
            }
            if (self.placed_mask & slot.requires_mask) != slot.requires_mask {
                continue;
            }
            let target = slot.resolved_placement(self.mirrored);
            if target.piece == placed.piece && target.same_cells(placed) {
                self.placed_mask |= bit;
                if self.placed_mask == 0b0111_1111 {
                    self.active = false;
                    self.completed = true;
                    return LockOutcome::Completed;
                }
                return LockOutcome::Hit;
            }
        }

        self.active = false;
        LockOutcome::Miss
    }
}

fn find_ready_slot(
    var: &OpenerVariation,
    mirrored: bool,
    placed_mask: u8,
    piece: Piece,
) -> Option<(usize, Placement)> {
    for (i, slot) in var.slots.iter().enumerate() {
        let bit = 1u8 << i;
        if (placed_mask & bit) != 0 {
            continue;
        }
        if (placed_mask & slot.requires_mask) != slot.requires_mask {
            continue;
        }
        let target = slot.resolved_placement(mirrored);
        if target.piece == piece {
            return Some((i, target));
        }
    }
    None
}

fn remaining_bag_slice(next_queue: &[Piece], placed_mask: u8, hold: Option<Piece>) -> Vec<Piece> {
    let placed_count = placed_mask.count_ones() as usize;
    let in_hand = 1 + usize::from(hold.is_some());
    let needed_from_queue = 7usize.saturating_sub(placed_count + in_hand);
    next_queue.iter().take(needed_from_queue).copied().collect()
}

pub fn can_solve_variation(var: &OpenerVariation, mirrored: bool, bag: &[Piece; 7]) -> bool {
    can_finish_from(var, mirrored, 0, None, bag)
}

/// Exact backtracking solver over the remaining pieces of the 7-bag (at most 7 pieces, instant).
fn can_finish_from(
    var: &OpenerVariation,
    mirrored: bool,
    placed_mask: u8,
    hold: Option<Piece>,
    queue: &[Piece],
) -> bool {
    if placed_mask == 0b0111_1111 {
        return true;
    }

    let (active, rest) = match queue.split_first() {
        Some((&first, tail)) => (first, tail),
        None => {
            // Queue exhausted: only the held piece remains
            if let Some(h) = hold {
                if let Some((idx, _)) = find_ready_slot(var, mirrored, placed_mask, h) {
                    return placed_mask | (1 << idx) == 0b0111_1111;
                }
            }
            return false;
        }
    };

    // Option 1: Place `active` directly
    if let Some((idx, _)) = find_ready_slot(var, mirrored, placed_mask, active) {
        if can_finish_from(var, mirrored, placed_mask | (1 << idx), hold, rest) {
            return true;
        }
    }

    // Option 2: Hold `active`
    match hold {
        Some(h) => {
            if let Some((idx, _)) = find_ready_slot(var, mirrored, placed_mask, h) {
                if can_finish_from(var, mirrored, placed_mask | (1 << idx), Some(active), rest) {
                    return true;
                }
            }
        }
        None => {
            if let Some((&next_p, tail2)) = rest.split_first() {
                if let Some((idx, _)) = find_ready_slot(var, mirrored, placed_mask, next_p) {
                    if can_finish_from(var, mirrored, placed_mask | (1 << idx), Some(active), tail2)
                    {
                        return true;
                    }
                }
            }
        }
    }

    false
}
