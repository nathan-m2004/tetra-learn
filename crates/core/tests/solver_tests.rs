use tetra_core::solver::eval::{extract_features, lock_rows};
use tetra_core::solver::{best_move, generate_moves, MidgameStyle, SolverConfig};
use tetra_core::{Board, GameState, Piece, Placement, Rotation, TSpinKind};

/// Builds a classic TSD cavity at center column x=4 with an overhang at (3, 2).
/// `T South` at (4, 1) cannot fall straight down because (3, 2) blocks (3, 1).
/// Rotating `T East` -> `T South` at (4, 1) produces a Full T-Spin Double.
fn tsd_cavity_board() -> Board {
    let mut b = Board::new();
    for x in 0..10 {
        if x != 4 {
            b.set_cell(x, 0, 1);
        }
        if !(3..=5).contains(&x) {
            b.set_cell(x, 1, 1);
        }
    }
    // Overhang on the left side of the slot
    b.set_cell(3, 2, 1);
    b
}

#[test]
fn movegen_finds_t_spin_under_overhang() {
    let board = tsd_cavity_board();
    let moves = generate_moves(&board.rows, Piece::T);
    let expected = Placement::new(Piece::T, Rotation::South, 4, 1);

    let found = moves
        .iter()
        .find(|m| m.placement.piece == Piece::T && m.placement.same_cells(expected));

    let cand = found.expect("movegen must find T South in TSD cavity under overhang");
    assert_eq!(
        cand.t_spin,
        TSpinKind::Full,
        "expected Full T-Spin for slot placement {:?}, got {:?}",
        cand.placement,
        cand.t_spin
    );
}

#[test]
fn tspin_profile_takes_ready_tsd() {
    let board = tsd_cavity_board();
    let expected = Placement::new(Piece::T, Rotation::South, 4, 1);
    let cfg = SolverConfig {
        beam_width: 24,
        depth: 2,
    };

    // Case A: active = T -> takes TSD directly without holding
    let sug_a = best_move(
        &board.rows,
        Piece::T,
        None,
        &[Piece::I, Piece::L, Piece::J],
        true,
        MidgameStyle::TSpinFreestyle,
        cfg,
    )
    .expect("solver should return a move for Case A");

    assert!(!sug_a.should_hold, "Case A should not hold T when TSD is ready");
    assert!(
        sug_a.target.piece == Piece::T && sug_a.target.same_cells(expected),
        "Case A expected TSD at {:?}, got {:?}",
        expected,
        sug_a.target
    );

    // Case B: active = O, hold = Some(T) -> holds O and takes TSD with T
    let sug_b = best_move(
        &board.rows,
        Piece::O,
        Some(Piece::T),
        &[Piece::I, Piece::L, Piece::J],
        true,
        MidgameStyle::TSpinFreestyle,
        cfg,
    )
    .expect("solver should return a move for Case B");

    assert!(sug_b.should_hold, "Case B should hold O to play held T");
    assert!(
        sug_b.target.piece == Piece::T && sug_b.target.same_cells(expected),
        "Case B expected TSD at {:?}, got {:?}",
        expected,
        sug_b.target
    );
}

#[test]
fn downstack_profile_clears_buried_hole() {
    let mut board = Board::new();
    // Row 0: buried hole at x = 4
    for x in 0..10 {
        if x != 4 {
            board.set_cell(x, 0, 1);
        }
    }
    // Row 1: filled except columns 8 and 9 (ready for an O or I piece to clear row 1)
    for x in 0..8 {
        board.set_cell(x, 1, 1);
    }

    let before = extract_features(&board.rows);
    assert_eq!(before.holes, 1);
    assert!(before.covered_cells > 0);

    let cfg = SolverConfig {
        beam_width: 24,
        depth: 2,
    };
    let sug = best_move(
        &board.rows,
        Piece::O,
        None,
        &[Piece::Z, Piece::S],
        true,
        MidgameStyle::Downstack,
        cfg,
    )
    .expect("solver should return a move");

    let (next_rows, lines) = lock_rows(&board.rows, sug.target);
    let after = extract_features(&next_rows);
    assert!(
        lines >= 1,
        "downstack should clear row 1 to uncover the hole, cleared {lines}"
    );
    assert!(
        after.covered_cells < before.covered_cells,
        "covered_cells should decrease: before={}, after={}",
        before.covered_cells,
        after.covered_cells
    );
}

#[test]
fn lst_profile_avoids_holes_on_empty_board() {
    let board = Board::new();
    let queue = [Piece::T, Piece::I, Piece::O, Piece::L, Piece::J, Piece::S];
    let cfg = SolverConfig::default();

    let sug = best_move(
        &board.rows,
        Piece::Z,
        None,
        &queue,
        true,
        MidgameStyle::Lst73,
        cfg,
    )
    .expect("solver should return a move on empty board");

    let (next_rows, _) = lock_rows(&board.rows, sug.target);
    let feats = extract_features(&next_rows);
    assert_eq!(
        feats.holes, 0,
        "LST 7-3 should not create holes on an empty board, target={:?}",
        sug.target
    );
}

#[test]
fn solver_self_play_15_pieces_all_styles() {
    let cfg = SolverConfig {
        beam_width: 16,
        depth: 3,
    };

    for style in [
        MidgameStyle::TSpinFreestyle,
        MidgameStyle::Lst73,
        MidgameStyle::Downstack,
    ] {
        let mut game = GameState::new(1337);

        for step in 0..15 {
            let next = game.next_pieces(5);
            let sug = best_move(
                &game.board.rows,
                game.active.piece,
                game.hold,
                &next,
                game.can_hold,
                style,
                cfg,
            )
            .unwrap_or_else(|| panic!("no move for {style:?} at step {step}"));

            if sug.should_hold {
                assert!(game.hold(), "hold failed for {style:?} at step {step}");
            }

            let t = sug.target;
            assert_eq!(
                game.active.piece, t.piece,
                "piece mismatch for {style:?} at step {step}"
            );
            assert!(
                !game.board.collides(t.piece, t.rot, t.x, t.y),
                "collision for {style:?} at step {step}: {t:?}"
            );
            assert!(
                game.board.collides(t.piece, t.rot, t.x, t.y - 1),
                "unsupported placement for {style:?} at step {step}: {t:?}"
            );

            game.active.rot = t.rot;
            game.active.x = t.x;
            game.active.y = t.y;
            game.active.last_was_rotation = true;
            game.hard_drop();
        }

        assert_eq!(game.pieces_placed, 15, "expected 15 pieces placed for {style:?}");
    }
}
