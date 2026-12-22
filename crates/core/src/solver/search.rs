use std::collections::HashSet;

use crate::board::{TSpinKind, BOARD_HEIGHT};
use crate::piece::{Piece, Placement};
use crate::solver::eval::{clear_score, evaluate, lock_rows};
use crate::solver::movegen::generate_moves;
use crate::solver::{MidgameStyle, SolverConfig, SolverSuggestion};

#[derive(Clone)]
struct BeamNode {
    rows: [u16; BOARD_HEIGHT],
    hold: Option<Piece>,
    queue_idx: usize,
    b2b: bool,
    combo: i32,
    accumulated_clear_score: i32,
    root_move: Option<(Placement, bool)>,
    total_score: i32,
}

#[allow(clippy::too_many_arguments)]
fn expand_piece(
    node: &BeamNode,
    piece: Piece,
    new_hold: Option<Piece>,
    new_queue_idx: usize,
    is_root: bool,
    should_hold: bool,
    style: MidgameStyle,
    out: &mut Vec<BeamNode>,
) {
    let moves = generate_moves(&node.rows, piece);
    for m in moves {
        let (next_rows, lines) = lock_rows(&node.rows, m.placement);
        let is_difficult = lines == 4 || (m.t_spin != TSpinKind::None && lines > 0);
        let (next_combo, next_b2b, b2b_active) = if lines > 0 {
            let c = node.combo + 1;
            let b = is_difficult;
            (c, b, node.b2b && is_difficult)
        } else {
            (-1, node.b2b, false)
        };

        let inc_clear = clear_score(
            &next_rows,
            lines,
            m.t_spin,
            b2b_active,
            next_combo.max(0),
            style,
        );
        let acc_clear = node.accumulated_clear_score + inc_clear;
        // Board heuristic score is evaluated on the resulting board (without double-counting clear_score)
        let board_eval = evaluate(&next_rows, 0, TSpinKind::None, false, 0, style);
        let total_score = acc_clear + board_eval;

        let root_move = if is_root {
            Some((m.placement, should_hold))
        } else {
            node.root_move
        };

        out.push(BeamNode {
            rows: next_rows,
            hold: new_hold,
            queue_idx: new_queue_idx,
            b2b: next_b2b,
            combo: next_combo,
            accumulated_clear_score: acc_clear,
            root_move,
            total_score,
        });
    }
}

pub fn best_move(
    rows: &[u16; BOARD_HEIGHT],
    active: Piece,
    hold: Option<Piece>,
    next_queue: &[Piece],
    can_hold: bool,
    style: MidgameStyle,
    cfg: SolverConfig,
) -> Option<SolverSuggestion> {
    if style == MidgameStyle::Off || cfg.beam_width == 0 || cfg.depth == 0 {
        return None;
    }

    let mut beam = vec![BeamNode {
        rows: *rows,
        hold,
        queue_idx: 0,
        b2b: false,
        combo: -1,
        accumulated_clear_score: 0,
        root_move: None,
        total_score: 0,
    }];

    let mut best_fallback: Option<SolverSuggestion> = None;

    for ply in 0..cfg.depth {
        let mut next_candidates: Vec<BeamNode> = Vec::with_capacity(beam.len() * 40);

        for node in &beam {
            if ply == 0 {
                // Play active directly
                expand_piece(
                    node,
                    active,
                    node.hold,
                    0,
                    true,
                    false,
                    style,
                    &mut next_candidates,
                );

                // Play using hold if allowed
                if can_hold {
                    match node.hold {
                        Some(held) => {
                            expand_piece(
                                node,
                                held,
                                Some(active),
                                0,
                                true,
                                true,
                                style,
                                &mut next_candidates,
                            );
                        }
                        None => {
                            if let Some(&first_next) = next_queue.first() {
                                expand_piece(
                                    node,
                                    first_next,
                                    Some(active),
                                    1,
                                    true,
                                    true,
                                    style,
                                    &mut next_candidates,
                                );
                            }
                        }
                    }
                }
            } else {
                let Some(&cur) = next_queue.get(node.queue_idx) else {
                    continue;
                };
                let base_q = node.queue_idx + 1;

                // Play current piece from queue directly
                expand_piece(
                    node,
                    cur,
                    node.hold,
                    base_q,
                    false,
                    false,
                    style,
                    &mut next_candidates,
                );

                // Play using hold
                match node.hold {
                    Some(held) => {
                        expand_piece(
                            node,
                            held,
                            Some(cur),
                            base_q,
                            false,
                            false,
                            style,
                            &mut next_candidates,
                        );
                    }
                    None => {
                        if let Some(&next_p) = next_queue.get(base_q) {
                            expand_piece(
                                node,
                                next_p,
                                Some(cur),
                                base_q + 1,
                                false,
                                false,
                                style,
                                &mut next_candidates,
                            );
                        }
                    }
                }
            }
        }

        if next_candidates.is_empty() {
            break;
        }

        next_candidates.sort_unstable_by_key(|a| std::cmp::Reverse(a.total_score));

        let mut seen: HashSet<([u16; BOARD_HEIGHT], Option<Piece>, usize)> =
            HashSet::with_capacity(cfg.beam_width * 2);
        let mut next_beam: Vec<BeamNode> = Vec::with_capacity(cfg.beam_width);

        for node in next_candidates {
            if seen.insert((node.rows, node.hold, node.queue_idx)) {
                next_beam.push(node);
                if next_beam.len() >= cfg.beam_width {
                    break;
                }
            }
        }

        if let Some(top) = next_beam.first() {
            if let Some((target, should_hold)) = top.root_move {
                best_fallback = Some(SolverSuggestion {
                    target,
                    should_hold,
                    score: top.total_score,
                });
            }
        }

        beam = next_beam;
    }

    best_fallback
}
