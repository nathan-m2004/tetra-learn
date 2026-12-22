use tetra_core::{
    GameState, MidgameStyle, OpenerId, Piece, Placement, Rotation, TSpinKind, BOARD_WIDTH,
    NEXT_QUEUE_LEN, VISIBLE_HEIGHT,
};
use web_sys::CanvasRenderingContext2d;

use crate::config::AppConfig;
use crate::theme::{BlockSkin, PiecePalette, ThemeColors};

const CELL: f64 = 28.0;
const SIDE_W: f64 = 136.0;
const BOARD_W: f64 = CELL * BOARD_WIDTH as f64;
const PEEK_ROWS: usize = 2;
const TOP_PAD: f64 = 18.0;
const BOARD_X: f64 = SIDE_W;
const BOARD_Y: f64 = TOP_PAD + CELL * PEEK_ROWS as f64;
const BOARD_H: f64 = CELL * VISIBLE_HEIGHT as f64;

pub const CANVAS_W: u32 = (SIDE_W * 2.0 + BOARD_W) as u32;
pub const CANVAS_H: u32 = (BOARD_Y + BOARD_H + 24.0) as u32;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FlashKind {
    None,
    Hit,
    Miss,
}

#[allow(clippy::too_many_arguments)]
pub fn render(
    ctx: &CanvasRenderingContext2d,
    game: &GameState,
    config: &AppConfig,
    pps: f64,
    target_ghost: Option<(Placement, bool)>,
    streak: u32,
    flash: FlashKind,
) {
    let colors = config.theme.colors();
    let palette = config.palette;
    let skin = config.skin;
    let midgame_style = config.midgame_style;

    // Background
    ctx.set_fill_style_str(colors.canvas_bg);
    ctx.fill_rect(0.0, 0.0, CANVAS_W as f64, CANVAS_H as f64);

    // Playfield background
    ctx.set_fill_style_str(colors.board_bg);
    ctx.fill_rect(BOARD_X, BOARD_Y, BOARD_W, BOARD_H);

    // Grid lines
    if config.grid_opacity > 0.0 {
        ctx.save();
        ctx.set_global_alpha(config.grid_opacity.clamp(0.0, 1.0));
        ctx.set_stroke_style_str(colors.grid);
        ctx.set_line_width(1.0);
        ctx.begin_path();
        for x in 0..=BOARD_WIDTH {
            let px = BOARD_X + x as f64 * CELL + 0.5;
            ctx.move_to(px, BOARD_Y);
            ctx.line_to(px, BOARD_Y + BOARD_H);
        }
        for y in 0..=VISIBLE_HEIGHT {
            let py = BOARD_Y + y as f64 * CELL + 0.5;
            ctx.move_to(BOARD_X, py);
            ctx.line_to(BOARD_X + BOARD_W, py);
        }
        ctx.stroke();
        ctx.restore();
    }

    // Board border
    let border_color = match flash {
        FlashKind::Hit => "#4ade80",
        FlashKind::Miss => "#f87171",
        FlashKind::None => colors.border,
    };
    ctx.set_stroke_style_str(border_color);
    ctx.set_line_width(2.0);
    ctx.stroke_rect(BOARD_X, BOARD_Y, BOARD_W, BOARD_H);

    // 1. Placed blocks (including 2 peek rows above top)
    let max_draw_y = VISIBLE_HEIGHT + PEEK_ROWS;
    for y in 0..max_draw_y {
        let row_mask = game.board.rows[y];
        if row_mask == 0 {
            continue;
        }
        for (x, &cid) in game.board.colors[y].iter().enumerate() {
            if (row_mask & (1 << x)) != 0 {
                let color = Piece::from_color_id(cid)
                    .map(|p| palette.color_for(p))
                    .unwrap_or("#64748b");
                draw_cell(ctx, x as i8, y as i8, color, 1.0, skin, false);
            }
        }
    }

    // Phase / Strategy label above playfield
    let (phase_text, phase_color) = if game.opener_tracker.active {
        (game.phase_label().to_string(), colors.accent)
    } else if midgame_style != MidgameStyle::Off {
        if game.opener_tracker.completed {
            let opener_name = match game.opener_id {
                OpenerId::Tki3 => "TKI-3",
                OpenerId::Mko => "MKO",
                OpenerId::Pco => "PCO",
                OpenerId::None => "Opener",
            };
            (
                format!("{opener_name} ✓ → {}", midgame_style.label()),
                "#4ade80",
            )
        } else if game.opener_id != OpenerId::None {
            (
                format!("Off-Book → {}", midgame_style.label()),
                "#f59e0b",
            )
        } else {
            (midgame_style.label().to_string(), "#c084fc")
        }
    } else {
        let color = if game.opener_tracker.completed {
            "#4ade80"
        } else {
            colors.muted
        };
        (game.phase_label().to_string(), color)
    };
    ctx.set_fill_style_str(phase_color);
    ctx.set_font("bold 13px ui-monospace, monospace");
    let _ = ctx.fill_text(&phase_text, BOARD_X + 2.0, 22.0);

    // 2. Strategy target ghost (subtle, no white border)
    let mut should_hold_alert = false;
    if let Some((target, should_hold)) = target_ghost {
        should_hold_alert = should_hold;
        let target_color = palette.color_for(target.piece);
        for (dx, dy) in target.piece.cells(target.rot) {
            draw_target_cell(
                ctx,
                target.x + dx,
                target.y + dy,
                target_color,
                config.target_ghost_opacity,
            );
        }
    }

    if !game.game_over {
        // 3. Drop preview of controlled piece (crisp white border)
        let gy = game.ghost_y();
        let active_color = palette.color_for(game.active.piece);
        for (dx, dy) in game.active.piece.cells(game.active.rot) {
            draw_ghost_cell(ctx, game.active.x + dx, gy + dy, active_color);
        }

        // 4. Active piece (solid + light white border)
        for (dx, dy) in game.active.piece.cells(game.active.rot) {
            draw_cell(
                ctx,
                game.active.x + dx,
                game.active.y + dy,
                active_color,
                1.0,
                skin,
                true,
            );
        }
    } else {
        ctx.set_fill_style_str("rgba(11, 15, 23, 0.75)");
        ctx.fill_rect(BOARD_X, BOARD_Y, BOARD_W, BOARD_H);
        ctx.set_fill_style_str("#f87171");
        ctx.set_font("bold 22px ui-monospace, monospace");
        let _ = ctx.fill_text("TOP OUT", BOARD_X + 86.0, BOARD_Y + BOARD_H * 0.48);
        ctx.set_fill_style_str(colors.text);
        ctx.set_font("13px ui-monospace, monospace");
        let _ = ctx.fill_text("Press R to Reset", BOARD_X + 76.0, BOARD_Y + BOARD_H * 0.54);
    }

    // Left panel: HOLD + optional Stats
    draw_panel_label(ctx, "HOLD", 20.0, BOARD_Y + 14.0, &colors);
    if should_hold_alert {
        ctx.set_fill_style_str(colors.panel_bg);
        ctx.fill_rect(16.0, BOARD_Y + 22.0, 104.0, 72.0);
        ctx.set_stroke_style_str("#f59e0b");
        ctx.set_line_width(2.5);
        ctx.stroke_rect(16.0, BOARD_Y + 22.0, 104.0, 72.0);
        ctx.set_fill_style_str("#f59e0b");
        ctx.set_font("bold 13px ui-monospace, monospace");
        let _ = ctx.fill_text("PRESS HOLD!", 22.0, BOARD_Y + 114.0);
    } else {
        draw_box(ctx, 16.0, BOARD_Y + 22.0, 104.0, 72.0, &colors);
    }
    if let Some(held) = game.hold {
        let alpha = if game.can_hold { 1.0 } else { 0.35 };
        draw_mini_piece(ctx, held, 68.0, BOARD_Y + 58.0, 18.0, alpha, palette);
    }

    if !config.zen_mode {
        // Stats on left panel
        let mut stats_y = BOARD_Y + 148.0;
        if let Some(acc) = game.opener_accuracy() {
            draw_stat(ctx, "ACCURACY", &format!("{:.0}%", acc), 20.0, stats_y, &colors);
            stats_y += 44.0;
        }
        draw_stat(ctx, "STREAK", &streak.to_string(), 20.0, stats_y, &colors);
        stats_y += 44.0;
        draw_stat(
            ctx,
            "PIECES",
            &game.pieces_placed.to_string(),
            20.0,
            stats_y,
            &colors,
        );
        stats_y += 44.0;
        draw_stat(
            ctx,
            "LINES",
            &game.lines_cleared.to_string(),
            20.0,
            stats_y,
            &colors,
        );
        stats_y += 44.0;
        draw_stat(ctx, "PPS", &format!("{:.2}", pps), 20.0, stats_y, &colors);
        stats_y += 44.0;
        if game.b2b_count > 1 {
            draw_stat(
                ctx,
                "B2B",
                &format!("x{}", game.b2b_count - 1),
                20.0,
                stats_y,
                &colors,
            );
            stats_y += 44.0;
        }
        if game.combo > 0 {
            draw_stat(
                ctx,
                "COMBO",
                &format!("{}x", game.combo),
                20.0,
                stats_y,
                &colors,
            );
        }

        // Last clear badge
        if let Some(clear) = game.last_clear {
            let label = match (clear.t_spin, clear.lines) {
                (TSpinKind::Full, 1) => "T-SPIN SINGLE",
                (TSpinKind::Full, 2) => "T-SPIN DOUBLE",
                (TSpinKind::Full, 3) => "T-SPIN TRIPLE",
                (TSpinKind::Full, _) => "T-SPIN",
                (TSpinKind::Mini, 1) => "T-SPIN MINI S",
                (TSpinKind::Mini, 2) => "T-SPIN MINI D",
                (TSpinKind::Mini, _) => "T-SPIN MINI",
                (TSpinKind::None, 4) => "QUAD",
                (TSpinKind::None, 3) => "TRIPLE",
                (TSpinKind::None, 2) => "DOUBLE",
                (TSpinKind::None, 1) => "SINGLE",
                _ => "",
            };
            if !label.is_empty() {
                ctx.set_fill_style_str("#c084fc");
                ctx.set_font("bold 12px ui-monospace, monospace");
                let _ = ctx.fill_text(label, 16.0, BOARD_Y + BOARD_H - 28.0);
            }
            if clear.perfect_clear {
                ctx.set_fill_style_str("#facc15");
                ctx.set_font("bold 13px ui-monospace, monospace");
                let _ = ctx.fill_text("ALL CLEAR!", 16.0, BOARD_Y + BOARD_H - 10.0);
            }
        }
    }

    // Right panel: NEXT (1..=5)
    let next_n = config.next_count.clamp(1, NEXT_QUEUE_LEN);
    let box_h = 26.0 + next_n as f64 * 62.0;
    let right_x = BOARD_X + BOARD_W + 16.0;
    draw_panel_label(ctx, "NEXT", right_x + 4.0, BOARD_Y + 14.0, &colors);
    draw_box(ctx, right_x, BOARD_Y + 22.0, 104.0, box_h, &colors);
    for (i, piece) in game.next_pieces(next_n).into_iter().enumerate() {
        let cy = BOARD_Y + 58.0 + i as f64 * 62.0;
        draw_mini_piece(ctx, piece, right_x + 52.0, cy, 17.0, 1.0, palette);
    }
}

fn cell_to_px(x: i8, y: i8) -> (f64, f64) {
    let px = BOARD_X + x as f64 * CELL;
    let py = BOARD_Y + (VISIBLE_HEIGHT as i8 - 1 - y) as f64 * CELL;
    (px, py)
}

fn draw_cell(
    ctx: &CanvasRenderingContext2d,
    x: i8,
    y: i8,
    color: &str,
    alpha: f64,
    skin: BlockSkin,
    active_outline: bool,
) {
    if x < 0 || x >= BOARD_WIDTH as i8 || y < 0 || y >= (VISIBLE_HEIGHT + PEEK_ROWS) as i8 {
        return;
    }
    let (px, py) = cell_to_px(x, y);
    let inner = CELL - 2.0;
    ctx.save();
    ctx.set_global_alpha(alpha);

    match skin {
        BlockSkin::Flat => {
            ctx.set_fill_style_str(color);
            ctx.fill_rect(px + 1.0, py + 1.0, inner, inner);
        }
        BlockSkin::Bevel => {
            ctx.set_fill_style_str(color);
            ctx.fill_rect(px + 1.0, py + 1.0, inner, inner);
            ctx.set_fill_style_str("rgba(255,255,255,0.22)");
            ctx.fill_rect(px + 1.0, py + 1.0, inner, 4.0);
            ctx.set_fill_style_str("rgba(0,0,0,0.22)");
            ctx.fill_rect(px + 1.0, py + CELL - 4.0, inner, 3.0);
        }
        BlockSkin::Neon => {
            ctx.set_fill_style_str(color);
            ctx.set_global_alpha(alpha * 0.25);
            ctx.fill_rect(px + 1.5, py + 1.5, CELL - 3.0, CELL - 3.0);
            ctx.set_global_alpha(alpha);
            ctx.set_stroke_style_str(color);
            ctx.set_line_width(2.0);
            ctx.stroke_rect(px + 2.0, py + 2.0, CELL - 4.0, CELL - 4.0);
        }
        BlockSkin::Glossy => {
            ctx.set_fill_style_str(color);
            ctx.fill_rect(px + 1.0, py + 1.0, inner, inner);
            ctx.set_fill_style_str("rgba(255,255,255,0.32)");
            ctx.fill_rect(px + 2.0, py + 2.0, inner - 2.0, inner * 0.42);
            ctx.set_fill_style_str("rgba(0,0,0,0.18)");
            ctx.fill_rect(px + 1.0, py + CELL - 5.0, inner, 4.0);
        }
    }

    if active_outline {
        ctx.set_stroke_style_str("rgba(255, 255, 255, 0.55)");
        ctx.set_line_width(1.5);
        ctx.stroke_rect(px + 1.5, py + 1.5, CELL - 3.0, CELL - 3.0);
    }

    ctx.restore();
}

fn draw_ghost_cell(ctx: &CanvasRenderingContext2d, x: i8, y: i8, color: &str) {
    if x < 0 || x >= BOARD_WIDTH as i8 || y < 0 || y >= (VISIBLE_HEIGHT + PEEK_ROWS) as i8 {
        return;
    }
    let (px, py) = cell_to_px(x, y);
    ctx.save();
    ctx.set_global_alpha(0.20);
    ctx.set_fill_style_str(color);
    ctx.fill_rect(px + 2.0, py + 2.0, CELL - 4.0, CELL - 4.0);
    ctx.set_global_alpha(0.92);
    ctx.set_stroke_style_str("#ffffff");
    ctx.set_line_width(2.0);
    ctx.stroke_rect(px + 2.0, py + 2.0, CELL - 4.0, CELL - 4.0);
    ctx.restore();
}

fn draw_target_cell(ctx: &CanvasRenderingContext2d, x: i8, y: i8, color: &str, opacity: f64) {
    if x < 0 || x >= BOARD_WIDTH as i8 || y < 0 || y >= (VISIBLE_HEIGHT + PEEK_ROWS) as i8 {
        return;
    }
    let (px, py) = cell_to_px(x, y);
    let fill_alpha = opacity.clamp(0.05, 0.90);
    let stroke_alpha = (fill_alpha * 1.4).min(1.0);
    ctx.save();
    ctx.set_global_alpha(fill_alpha);
    ctx.set_fill_style_str(color);
    ctx.fill_rect(px + 1.5, py + 1.5, CELL - 3.0, CELL - 3.0);
    ctx.set_global_alpha(stroke_alpha);
    ctx.set_stroke_style_str(color);
    ctx.set_line_width(1.0);
    ctx.stroke_rect(px + 1.5, py + 1.5, CELL - 3.0, CELL - 3.0);
    ctx.restore();
}

fn draw_mini_piece(
    ctx: &CanvasRenderingContext2d,
    piece: Piece,
    cx: f64,
    cy: f64,
    size: f64,
    alpha: f64,
    palette: PiecePalette,
) {
    let cells = piece.cells(Rotation::North);
    let (mut min_x, mut max_x, mut min_y, mut max_y) = (10, -10, 10, -10);
    for (dx, dy) in cells {
        min_x = min_x.min(dx);
        max_x = max_x.max(dx);
        min_y = min_y.min(dy);
        max_y = max_y.max(dy);
    }
    let w = (max_x - min_x + 1) as f64 * size;
    let h = (max_y - min_y + 1) as f64 * size;
    let ox = cx - w / 2.0;
    let oy = cy - h / 2.0;

    ctx.save();
    ctx.set_global_alpha(alpha);
    ctx.set_fill_style_str(palette.color_for(piece));
    for (dx, dy) in cells {
        let px = ox + (dx - min_x) as f64 * size;
        let py = oy + (max_y - dy) as f64 * size;
        ctx.fill_rect(px + 1.0, py + 1.0, size - 2.0, size - 2.0);
    }
    ctx.restore();
}

fn draw_panel_label(
    ctx: &CanvasRenderingContext2d,
    text: &str,
    x: f64,
    y: f64,
    colors: &ThemeColors,
) {
    ctx.set_fill_style_str(colors.muted);
    ctx.set_font("bold 12px ui-monospace, monospace");
    let _ = ctx.fill_text(text, x, y);
}

fn draw_box(
    ctx: &CanvasRenderingContext2d,
    x: f64,
    y: f64,
    w: f64,
    h: f64,
    colors: &ThemeColors,
) {
    ctx.set_fill_style_str(colors.panel_bg);
    ctx.fill_rect(x, y, w, h);
    ctx.set_stroke_style_str(colors.border);
    ctx.set_line_width(1.5);
    ctx.stroke_rect(x, y, w, h);
}

fn draw_stat(
    ctx: &CanvasRenderingContext2d,
    label: &str,
    value: &str,
    x: f64,
    y: f64,
    colors: &ThemeColors,
) {
    ctx.set_fill_style_str(colors.muted);
    ctx.set_font("bold 11px ui-monospace, monospace");
    let _ = ctx.fill_text(label, x, y);
    ctx.set_fill_style_str(colors.text);
    ctx.set_font("bold 18px ui-monospace, monospace");
    let _ = ctx.fill_text(value, x, y + 20.0);
}
