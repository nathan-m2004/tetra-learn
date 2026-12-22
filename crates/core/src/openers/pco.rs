use crate::openers::{OpenerId, OpenerSlot, OpenerVariation};
use crate::piece::{Piece::*, Placement, Rotation::*};

/// PCO (Perfect Clear Opener — Bag 1).
/// Builds a 100% solid 6x4 box on cols 0..6 (rows 0..4, mask 0b00_0011_1111 in every row 0..4)
/// using I, O, J, L, S, Z, plus T placed cleanly in the 4x4 PC well (cols 6..10).
///
/// Row 3: L(0,1,2) J(3,4,5)
/// Row 2: L(0) Z(1) O(2,3) S(4) J(5)
/// Row 1: Z(0,1) O(2,3) S(4,5)
/// Row 0: Z(0) I(1,2,3,4) S(5)   | T(6,7,8) + T(7,1)
pub const VARIATIONS: &[OpenerVariation] = &[OpenerVariation {
    id: OpenerId::Pco,
    name: "PCO (Perfect Clear)",
    slots: [
        OpenerSlot::new(Placement::new(I, North, 2, 0), 0, false),
        OpenerSlot::new(Placement::new(S, East, 4, 1), 0, false),
        OpenerSlot::new(Placement::new(Z, East, 0, 1), 0, false),
        OpenerSlot::new(Placement::new(O, North, 2, 1), 1 << 0, false),
        OpenerSlot::new(Placement::new(J, South, 4, 3), (1 << 1) | (1 << 3), false),
        OpenerSlot::new(Placement::new(L, South, 1, 3), (1 << 2) | (1 << 3), false),
        OpenerSlot::new(Placement::new(T, North, 7, 0), 0, true),
    ],
}];
