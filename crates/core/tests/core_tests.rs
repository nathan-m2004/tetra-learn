use tetra_core::{
    BagGenerator, Board, GameState, Piece, RotateDir, Rotation, TSpinKind, BOARD_WIDTH,
};

#[test]
fn seven_bag_contains_all_pieces_each_bag() {
    let mut bag = BagGenerator::new(42);
    for _ in 0..20 {
        let mut seen = [false; 7];
        for _ in 0..7 {
            let p = bag.next_piece();
            assert!(!seen[p.index()], "duplicate piece in 7-bag: {p:?}");
            seen[p.index()] = true;
        }
        assert!(seen.iter().all(|&s| s));
    }
}

#[test]
fn board_line_clear_and_shift() {
    let mut board = Board::new();
    // Fill bottom row except columns 3..=6, and place a marker cell on row 1 col 0
    for x in 0..BOARD_WIDTH {
        if !(3..=6).contains(&x) {
            board.set_cell(x, 0, Piece::J.color_id());
        }
    }
    board.set_cell(0, 1, Piece::O.color_id());

    // Drop horizontal I piece at x=4, y=0 (covers cols 3,4,5,6)
    let cleared = board.lock_piece(Piece::I, Rotation::North, 4, 0);
    assert_eq!(cleared, 1);
    // Marker from row 1 should now be at row 0
    assert!(board.is_occupied(0, 0));
    assert!(!board.is_occupied(0, 1));
    assert_eq!(board.colors[0][0], Piece::O.color_id());
}

#[test]
fn srs_wall_kick_and_180_rotation() {
    let mut game = GameState::new(123);
    game.active.piece = Piece::T;
    game.active.rot = Rotation::East;
    game.active.x = 0; // T-East has spine at x=0 and nose at x=1
    game.active.y = 10;

    // Rotating East -> North needs x=-1 which is out of bounds, so SRS kicks it to x=1
    assert!(game.rotate(RotateDir::Ccw));
    assert_eq!(game.active.rot, Rotation::North);
    assert_eq!(game.active.x, 1);

    // 180 rotation from North -> South
    assert!(game.rotate(RotateDir::Flip180));
    assert_eq!(game.active.rot, Rotation::South);
}

#[test]
fn t_spin_full_detection() {
    let mut board = Board::new();
    // Classic TSD pocket centered at (4, 1) with T facing South:
    // Occupied corners: (3, 2), (3, 0), (5, 0) — 3 corners; wait: South front corners are (3,0) and (5,0)
    board.set_cell(3, 2, 1);
    board.set_cell(3, 0, 1);
    board.set_cell(5, 0, 1);

    let kind = board.detect_t_spin(Piece::T, Rotation::South, 4, 1, true, 1);
    assert_eq!(kind, TSpinKind::Full);

    // Moving after rotation cancels T-Spin
    let none = board.detect_t_spin(Piece::T, Rotation::South, 4, 1, false, 1);
    assert_eq!(none, TSpinKind::None);
}

#[test]
fn hold_and_undo_restore_state() {
    let mut game = GameState::new(999);
    let initial_active = game.active.piece;
    let initial_next = game.next_pieces(5);

    assert!(game.hold());
    assert_eq!(game.hold, Some(initial_active));
    assert_eq!(game.active.piece, initial_next[0]);
    assert!(!game.can_hold);
    assert!(!game.hold(), "cannot hold twice before locking");

    // Hard drop unlocks hold
    game.hard_drop();
    assert_eq!(game.pieces_placed, 1);
    assert!(game.can_hold);

    // Undo hard drop
    assert!(game.undo());
    assert_eq!(game.pieces_placed, 0);
    assert!(!game.can_hold);
    assert_eq!(game.active.piece, initial_next[0]);

    // Undo hold
    assert!(game.undo());
    assert_eq!(game.hold, None);
    assert_eq!(game.active.piece, initial_active);
    assert_eq!(game.next_pieces(5), initial_next);
}
