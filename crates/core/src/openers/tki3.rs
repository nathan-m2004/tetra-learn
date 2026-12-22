use crate::openers::{OpenerId, OpenerSlot, OpenerVariation};
use crate::piece::{Piece::*, Placement, Rotation::*};

/// TKI-3 variations (Bag 1 T-Spin Double).
/// All coordinates are bottom-up (`y = 0` is floor, `x = 0..10`).
pub const VARIATIONS: &[OpenerVariation] = &[
    // TKI-3 Flat Top:
    // Row 0: J(0,1,2) _ I(4,5,6,7) O(8,9)
    // Row 1: J(0) S(1) _ _ _ Z(5,6) L(7) O(8,9)
    // Row 2: S(0,1) . . Z(4,5) . L(7,8,9)   <-- Z(4,2) is TSD overhang
    // Finisher: T South (3, 1) -> Full T-Spin Double clearing rows 0 & 1
    OpenerVariation {
        id: OpenerId::Tki3,
        name: "TKI-3 (Flat Top)",
        slots: [
            OpenerSlot::new(Placement::new(I, North, 5, 0), 0, false),
            OpenerSlot::new(Placement::new(J, North, 1, 0), 0, false),
            OpenerSlot::new(Placement::new(O, North, 8, 0), 0, false),
            OpenerSlot::new(Placement::new(Z, North, 5, 1), 1 << 0, false),
            OpenerSlot::new(Placement::new(L, South, 8, 2), (1 << 0) | (1 << 2), false),
            OpenerSlot::new(Placement::new(S, East, 0, 2), 1 << 1, false),
            OpenerSlot::new(Placement::new(T, South, 3, 1), 0b0011_1111, true),
        ],
    },
    // TKI-3 Castle Top:
    // Row 0: L(0,1) _ I(3,4,5,6) J(7,8,9)
    // Row 1: L(0) _ _ _ Z(4,5) S(6) J(7) O(8,9)
    // Row 2: L(0) . . Z(3,4) S(5,6) . O(8,9) <-- Z(3,2) is TSD overhang
    // Finisher: T South (2, 1) -> Full T-Spin Double clearing rows 0 & 1
    OpenerVariation {
        id: OpenerId::Tki3,
        name: "TKI-3 (Castle Top)",
        slots: [
            OpenerSlot::new(Placement::new(I, North, 4, 0), 0, false),
            OpenerSlot::new(Placement::new(L, East, 0, 1), 0, false),
            OpenerSlot::new(Placement::new(J, North, 8, 0), 0, false),
            OpenerSlot::new(Placement::new(Z, North, 4, 1), 1 << 0, false),
            OpenerSlot::new(Placement::new(O, North, 8, 1), 1 << 2, false),
            OpenerSlot::new(Placement::new(S, West, 6, 2), (1 << 0) | (1 << 3), false),
            OpenerSlot::new(Placement::new(T, South, 2, 1), 0b0011_1111, true),
        ],
    },
    // TKI-3 Fonzie Top (L vertical on col 7, doesn't wait for O):
    OpenerVariation {
        id: OpenerId::Tki3,
        name: "TKI-3 (Fonzie Top)",
        slots: [
            OpenerSlot::new(Placement::new(I, North, 5, 0), 0, false),
            OpenerSlot::new(Placement::new(J, North, 1, 0), 0, false),
            OpenerSlot::new(Placement::new(O, North, 8, 0), 0, false),
            OpenerSlot::new(Placement::new(Z, North, 5, 1), 1 << 0, false),
            OpenerSlot::new(Placement::new(L, West, 7, 2), 1 << 0, false),
            OpenerSlot::new(Placement::new(S, East, 0, 2), 1 << 1, false),
            OpenerSlot::new(Placement::new(T, South, 3, 1), 0b0011_1111, true),
        ],
    },
];
