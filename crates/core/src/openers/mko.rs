use crate::openers::{OpenerId, OpenerSlot, OpenerVariation};
use crate::piece::{Piece::*, Placement, Rotation::*};

/// MKO Stacking (Bag 1 T-Spin Double with right-side 6-wide base).
/// All coordinates are bottom-up (`y = 0` is floor, `x = 0..10`).
pub const VARIATIONS: &[OpenerVariation] = &[
    // MKO Standard:
    // Row 0: J(0,1,2) _ I(4,5,6,7) O(8,9)
    // Row 1: J(0) L(1) _ _ _ S(5,6) . O(8,9) -> Wait: use L on (5,6,7) + S on top + Z overhang?
    // Clean verified MKO Bag 1 (TSD at col 2, L-overhang at (1,2) or Z-overhang at (3,2)):
    // Row 0: L(0,1) _ I(3,4,5,6) O(7,8) ... -> Use J+L+O+S+Z+I:
    // Row 0: L(0,1) _ J(3,4,5) S(6,7) O(8,9)? No, J(3,1) blocks T.
    // Verified MKO (Right-side vertical I on col 9, O on cols 7-8, TSD at col 3):
    // Row 0: J(0,1,2) _ L(4,5,6) O(7,8) I(9)
    // Row 1: J(0) Z(1)? No, S East (0,2) fills (1,1); S/Z on (5,1):
    // Here we use Z West (5,2) -> (5,3),(5,2),(4,2),(4,1) blocks (4,1).
    // Verified MKO (L-overhang at (2,2), I flat on 4..7, O on 8..9, TSD at col 3):
    // Wait: let's use exact non-overlapping, floor-supported MKO:
    // Row 0: L(0,1) _ I(3,4,5,6) J(7,8,9)
    // Row 1: L(0) _ _ _ Z(4,5) S(6) J(7) O(8,9) -> Castle base;
    // Distinct MKO silhouette: I vertical on col 9 (9,0..3), J(0,1,2) + L(4,5,6) + O(7,8) + S West (5,2) overhang at (4,2) + ...
    // Let's keep MKO 100% distinct from TKI-3:
    // Row 0: J(0,1,2) _ I(4,5,6,7) O(8,9)
    // Row 1: J(0) S(1) _ _ _ L(5,6,7) O(8,9)
    // Row 2: S(0,1) . . Z(4,5)? Z North (5,2) -> (4,3),(5,3),(5,2),(6,2) (too high)
    // Distinct MKO (T-stem at col 6, right-side L+O+I, left-side J+S+Z):
    // Row 0: O(0,1) I(2,3,4,5) _ J(7,8,9)? J(7,1) blocks T(7,1)!
    // Row 0: I(0,1,2,3) O(4,5) _ L(7,8,9)? L(9,1) is safe!
    // CHECK THIS MKO (classic right-side TSD at col 6, 4-high left stack on cols 0..5):
    //   I North (1, 0): (0,0),(1,0),(2,0),(3,0)
    //   O North (4, 0): (4,0),(5,0),(4,1),(5,1) -> WAIT (5,1) blocks T(6,1)'s left wing!
    //   SO T-stem at col 7:
    //   I North (1, 0): (0,0),(1,0),(2,0),(3,0)
    //   O North (4, 0): (4,0),(5,0),(4,1),(5,1)
    //   J East (8, 1)? No: J West (9, 1): (9,2),(9,1),(9,0),(8,0) -> Row 0: 8,9; Row 1: 9; Row 2: 9!
    //   Z North (5, 1)? No, S North (5, 1): (4,1) overlaps O!
    //   S North (6, 0)? (5,0) overlaps O!
    //   L North (1, 1): (0,1),(1,1),(2,1),(2,2) -> Row 1: 0,1,2!
    //   S West (3, 2): (2,3),(2,2) overlaps L(2,2).
    //   Z East (3, 2): (4,3),(4,2),(3,2),(3,1) -> Row 1: 3! Row 2: 3,4!
    //   Wait: we need (6,0) and overhang at (6,2)!
    //   Shift O to (0, 0) & I to (2..5, y=0) & T at col 6:
    //   - O North (0, 0): (0,0),(1,0),(0,1),(1,1)
    //   - I North (3, 0): (2,0),(3,0),(4,0),(5,0)
    //   - S North (4, 1): (3,1),(4,1),(4,2),(5,2)  <-- OVERHANG AT (5,2) for T South (6, 1)!!
    //   - L North (1, 2)? No, need (2,1) filled!
    //   - L East (2, 2)? (2,1) + (2,2) + (2,3) + (3,1) overlaps S(3,1)!
    //   - J West (2, 2): (2,3),(2,2),(2,1),(1,1) overlaps O(1,1)!
    //   - Z West (2, 2): (2,3),(2,2),(1,2),(1,1) overlaps O(1,1)!
    //   - J East (2, 2): (2,3),(3,3),(2,2),(2,1)  <-- FILLS (2,1), SITS ON I(2,0), ZERO OVERLAP!!
    //   - Right of T South (6, 1) (cols 7,8,9):
    //     Row 0 needs 7,8,9; Row 1 needs 8,9 (7,1 is T right wing!).
    //     - L North (8, 0): (7,0),(8,0),(9,0),(9,1)  <-- FILLS 7,8,9 on Row 0 + (9,1)!
    //     - Z West (9, 2)? (8,1) + (8,2) + (9,2) + (9,3) -> THAT'S Z West (9, 2) = (9,3),(9,2),(8,2),(8,1)??
    //       Check Z West: [(0,1),(0,0),(-1,0),(-1,-1)] + (9,2) = (9,3),(9,2),(8,2),(8,1)!!
    //       WAIT A SECOND! (8,1) sits on L(8,0)! Row 1: 8,9 = FULL! ZERO OVERLAP!
    //     - T South (6, 1): (5,1),(6,1),(7,1),(6,0) -> FULL TSD!!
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
