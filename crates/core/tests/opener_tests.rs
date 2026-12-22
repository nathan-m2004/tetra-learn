use tetra_core::{
    BagMode, Board, GameState, OpenerId, OpenerVariation, Piece, Placement, Rotation, TSpinKind,
    BOARD_HEIGHT, BOARD_WIDTH,
};

#[test]
fn mirror_exact_cells() {
    let rots = [
        Rotation::North,
        Rotation::East,
        Rotation::South,
        Rotation::West,
    ];
    for piece in Piece::ALL {
        for rot in rots {
            let p = Placement::new(piece, rot, 4, 5);
            let m = p.mirror();
            let expected: Vec<(i8, i8)> = p.cells().into_iter().map(|(x, y)| (9 - x, y)).collect();
            let actual = m.cells();
            for cell in &expected {
                assert!(
                    actual.contains(cell),
                    "mirror mismatch for {piece:?} {rot:?}: expected {expected:?}, got {actual:?}"
                );
            }
        }
    }
}

fn topological_order(var: &OpenerVariation) -> Vec<usize> {
    let mut order = Vec::with_capacity(7);
    let mut placed = 0u8;
    while order.len() < 7 {
        let mut progressed = false;
        for (i, slot) in var.slots.iter().enumerate() {
            let bit = 1u8 << i;
            if (placed & bit) != 0 {
                continue;
            }
            if (placed & slot.requires_mask) == slot.requires_mask {
                order.push(i);
                placed |= bit;
                progressed = true;
            }
        }
        assert!(progressed, "cyclic requires_mask in {}", var.name);
    }
    order
}

#[test]
fn all_openers_geometry_valid() {
    for opener in [OpenerId::Tki3, OpenerId::Mko, OpenerId::Pco] {
        assert!(!opener.variations().is_empty());
        for var in opener.variations() {
            // Check all 7 distinct pieces are present
            let mut seen = [false; 7];
            for slot in &var.slots {
                assert!(
                    !seen[slot.placement.piece.index()],
                    "duplicate piece {:?} in {}",
                    slot.placement.piece,
                    var.name
                );
                seen[slot.placement.piece.index()] = true;
            }

            let order = topological_order(var);
            for &mirrored in &[false, true] {
                let mut board = Board::new();
                for &idx in &order {
                    let slot = var.slots[idx];
                    let p = slot.resolved_placement(mirrored);
                    // Bounds & no collision
                    for (cx, cy) in p.cells() {
                        assert!(
                            (0..BOARD_WIDTH as i8).contains(&cx)
                                && (0..BOARD_HEIGHT as i8).contains(&cy),
                            "out of bounds in {} (mirrored={mirrored}): {p:?} cell ({cx},{cy})",
                            var.name
                        );
                        assert!(
                            !board.is_occupied(cx, cy),
                            "overlap in {} (mirrored={mirrored}) slot {idx}: {p:?} cell ({cx},{cy})",
                            var.name
                        );
                    }
                    // Must be supported (cannot float in mid-air)
                    assert!(
                        board.collides(p.piece, p.rot, p.x, p.y - 1),
                        "floating piece in {} (mirrored={mirrored}) slot {idx}: {p:?}",
                        var.name
                    );
                    board.lock_piece(p.piece, p.rot, p.x, p.y);
                }
            }
        }
    }
}

#[test]
fn tki3_and_mko_produce_real_tsd() {
    for opener in [OpenerId::Tki3, OpenerId::Mko] {
        for var in opener.variations() {
            let order = topological_order(var);
            for &mirrored in &[false, true] {
                let mut board = Board::new();
                let mut finisher = None;
                for &idx in &order {
                    let slot = var.slots[idx];
                    let p = slot.resolved_placement(mirrored);
                    if slot.is_finisher {
                        finisher = Some(p);
                    } else {
                        let cleared = board.lock_piece(p.piece, p.rot, p.x, p.y);
                        assert_eq!(
                            cleared, 0,
                            "non-finisher cleared line in {} (mirrored={mirrored})",
                            var.name
                        );
                    }
                }
                let t = finisher.expect("missing finisher slot");
                assert_eq!(t.piece, Piece::T);
                let spin = board.detect_t_spin(t.piece, t.rot, t.x, t.y, true, 1);
                assert_eq!(
                    spin,
                    TSpinKind::Full,
                    "{} (mirrored={mirrored}) did not produce Full T-Spin",
                    var.name
                );
                let lines = board.lock_piece(t.piece, t.rot, t.x, t.y);
                assert_eq!(
                    lines, 2,
                    "{} (mirrored={mirrored}) cleared {lines} lines instead of 2 (TSD)",
                    var.name
                );
            }
        }
    }
}

#[test]
fn pco_fills_exact_6x4_box() {
    let var = &OpenerId::Pco.variations()[0];
    let order = topological_order(var);

    // Normal orientation: cols 0..6 (mask 0b00_0011_1111 = 0x3F) on rows 0..4, cols 6..10 empty
    let mut board = Board::new();
    for &idx in &order {
        let slot = var.slots[idx];
        if slot.is_finisher {
            continue;
        }
        let p = slot.resolved_placement(false);
        let cleared = board.lock_piece(p.piece, p.rot, p.x, p.y);
        assert_eq!(cleared, 0);
    }
    for (y, &row) in board.rows.iter().enumerate().take(4) {
        assert_eq!(
            row, 0b00_0011_1111,
            "PCO row {y} expected 0b00_0011_1111, got {row:010b}",
        );
    }
    for (y, &row) in board.rows.iter().enumerate().take(8).skip(4) {
        assert_eq!(row, 0, "PCO row {y} should be empty");
    }
}

#[test]
fn valid_bag_generator_100_runs() {
    for opener in [OpenerId::Tki3, OpenerId::Mko, OpenerId::Pco] {
        for seed in 1..=100u64 {
            let mut game = GameState::new_with_strategy(seed, opener, BagMode::ValidForOpener);
            assert!(
                game.opener_tracker.active,
                "opener {opener:?} should be active on seed {seed}"
            );

            for step in 0..7 {
                let hint = game
                    .current_hint()
                    .unwrap_or_else(|| panic!("missing hint for {opener:?} seed {seed} step {step}"));
                if hint.should_hold {
                    assert!(
                        game.hold(),
                        "hold failed for {opener:?} seed {seed} step {step}"
                    );
                }
                let hint2 = game
                    .current_hint()
                    .unwrap_or_else(|| panic!("missing hint after hold for {opener:?} seed {seed}"));
                assert!(!hint2.should_hold);
                assert_eq!(game.active.piece, hint2.target.piece);

                // Place directly at target (simulating player reaching target placement)
                game.active.rot = hint2.target.rot;
                game.active.x = hint2.target.x;
                game.active.y = hint2.target.y;
                game.active.last_was_rotation = true;
                game.hard_drop();
            }

            assert!(
                game.opener_tracker.completed,
                "{opener:?} seed {seed} did not complete after 7 pieces (hits={})",
                game.opener_hits
            );
            assert_eq!(game.opener_hits, 7);
            assert_eq!(game.opener_attempts, 7);
        }
    }
}

#[test]
fn undo_restores_opener_tracker() {
    let mut game = GameState::new_with_strategy(42, OpenerId::Tki3, BagMode::ValidForOpener);
    assert!(game.current_hint().is_some());

    // Place 2 pieces accurately
    for _ in 0..2 {
        let hint = game.current_hint().unwrap();
        if hint.should_hold {
            game.hold();
        }
        let h = game.current_hint().unwrap();
        game.active.rot = h.target.rot;
        game.active.x = h.target.x;
        game.active.y = h.target.y;
        game.hard_drop();
    }
    assert_eq!(game.opener_hits, 2);
    assert!(game.opener_tracker.active);

    // Deliberately miss the 3rd piece (drop at spawn x=4 if target isn't there, else x=0)
    let h3 = game.current_hint().unwrap();
    if h3.should_hold {
        game.hold();
    }
    let h3b = game.current_hint().unwrap();
    let wrong_x = if h3b.target.x == 4 { 0 } else { 4 };
    game.active.x = wrong_x;
    game.active.rot = Rotation::North;
    game.hard_drop();

    assert!(!game.opener_tracker.active);
    assert!(game.current_hint().is_none());

    // Undo restores the opener tracker and hint!
    assert!(game.undo());
    assert!(game.opener_tracker.active);
    assert!(game.current_hint().is_some());
}
