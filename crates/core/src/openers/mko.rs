use crate::openers::{OpenerId, OpenerSlot, OpenerVariation};
use crate::piece::{Piece::*, Placement, Rotation::*};

/// MKO Stacking (Bag 1 T-Spin Double at col 6 with clean left/right stacks).
/// All coordinates are bottom-up (`y = 0` is floor, `x = 0..10`).
///
/// Row 3: . . J J . . . . . Z
/// Row 2: . . J . S S . . Z Z   <-- S(5,2) is TSD overhang
/// Row 1: O O J S S . . . Z L
/// Row 0: O O I I I I . L L L
/// Finisher: T South (6, 1) -> Full T-Spin Double clearing rows 0 & 1.
pub const VARIATIONS: &[OpenerVariation] = &[
    OpenerVariation {
        id: OpenerId::Mko,
        name: "MKO Stacking",
        slots: [
            OpenerSlot::new(Placement::new(O, North, 0, 0), 0, false),
            OpenerSlot::new(Placement::new(I, North, 3, 0), 0, false),
            OpenerSlot::new(Placement::new(L, North, 8, 0), 0, false),
            OpenerSlot::new(Placement::new(S, North, 4, 1), 1 << 1, false),
            OpenerSlot::new(Placement::new(J, East, 2, 2), 1 << 1, false),
            OpenerSlot::new(Placement::new(Z, West, 9, 2), 1 << 2, false),
            OpenerSlot::new(Placement::new(T, South, 6, 1), 0b0011_1111, true),
        ],
    },
];
