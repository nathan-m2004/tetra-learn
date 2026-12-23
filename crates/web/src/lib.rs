mod audio;
mod config;
mod input;
mod renderer;
mod stats;
mod theme;

use std::cell::RefCell;
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::rc::Rc;

use tetra_core::{
    best_move, BagMode, ClearInfo, GameState, MidgameStyle, OpenerId, Piece, Placement, Rotation,
    SolverConfig, TSpinKind, BOARD_HEIGHT, NEXT_QUEUE_LEN,
};
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{
    CanvasRenderingContext2d, Document, HtmlCanvasElement, HtmlElement, HtmlInputElement,
    HtmlSelectElement, KeyboardEvent, MessageEvent, Worker, WorkerOptions, WorkerType,
};

use crate::audio::{AudioEngine, Sfx};
use crate::config::{AppConfig, KeyBinds, TrainingMode};
use crate::input::InputState;
use crate::renderer::FlashKind;
use crate::stats::StatsStore;
use crate::theme::{BlockSkin, ColorTheme, PiecePalette};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BindAction {
    Left,
    Right,
    SoftDrop,
    HardDrop,
    RotCw,
    RotCcw,
    Rot180,
    Hold,
    Undo,
    Reset,
}

impl BindAction {
    const ALL: [BindAction; 10] = [
        BindAction::Left,
        BindAction::Right,
        BindAction::SoftDrop,
        BindAction::HardDrop,
        BindAction::RotCw,
        BindAction::RotCcw,
        BindAction::Rot180,
        BindAction::Hold,
        BindAction::Undo,
        BindAction::Reset,
    ];

    const fn element_id(self) -> &'static str {
        match self {
            BindAction::Left => "bind-left",
            BindAction::Right => "bind-right",
            BindAction::SoftDrop => "bind-soft_drop",
            BindAction::HardDrop => "bind-hard_drop",
            BindAction::RotCw => "bind-rot_cw",
            BindAction::RotCcw => "bind-rot_ccw",
            BindAction::Rot180 => "bind-rot_180",
            BindAction::Hold => "bind-hold",
            BindAction::Undo => "bind-undo",
            BindAction::Reset => "bind-reset",
        }
    }

    fn get(self, b: &KeyBinds) -> &str {
        match self {
            BindAction::Left => &b.left,
            BindAction::Right => &b.right,
            BindAction::SoftDrop => &b.soft_drop,
            BindAction::HardDrop => &b.hard_drop,
            BindAction::RotCw => &b.rot_cw,
            BindAction::RotCcw => &b.rot_ccw,
            BindAction::Rot180 => &b.rot_180,
            BindAction::Hold => &b.hold,
            BindAction::Undo => &b.undo,
            BindAction::Reset => &b.reset,
        }
    }

    fn set(self, b: &mut KeyBinds, code: String) {
        match self {
            BindAction::Left => b.left = code,
            BindAction::Right => b.right = code,
            BindAction::SoftDrop => b.soft_drop = code,
            BindAction::HardDrop => b.hard_drop = code,
            BindAction::RotCw => b.rot_cw = code,
            BindAction::RotCcw => b.rot_ccw = code,
            BindAction::Rot180 => b.rot_180 = code,
            BindAction::Hold => b.hold = code,
            BindAction::Undo => b.undo = code,
            BindAction::Reset => b.reset = code,
        }
    }
}

fn pretty_key(code: &str) -> String {
    match code {
        "ArrowLeft" => "←".into(),
        "ArrowRight" => "→".into(),
        "ArrowDown" => "↓".into(),
        "ArrowUp" => "↑".into(),
        "Space" => "Space".into(),
        "Backspace" => "Bksp".into(),
        "Escape" => "Esc".into(),
        "Enter" => "Enter".into(),
        "Tab" => "Tab".into(),
        "ShiftLeft" => "LShift".into(),
        "ShiftRight" => "RShift".into(),
        "ControlLeft" => "LCtrl".into(),
        "ControlRight" => "RCtrl".into(),
        "AltLeft" => "LAlt".into(),
        "AltRight" => "RAlt".into(),
        other => {
            if let Some(letter) = other.strip_prefix("Key") {
                letter.into()
            } else if let Some(digit) = other.strip_prefix("Digit") {
                digit.into()
            } else {
                other.into()
            }
        }
    }
}

fn piece_from_id(id: u8) -> Option<Piece> {
    Piece::ALL.get(id as usize).copied()
}

fn rot_from_id(id: u8) -> Option<Rotation> {
    match id {
        0 => Some(Rotation::North),
        1 => Some(Rotation::East),
        2 => Some(Rotation::South),
        3 => Some(Rotation::West),
        _ => None,
    }
}

fn parse_suggestion(s: &str) -> Option<(Placement, bool)> {
    let mut parts = s.split(',');
    let piece = piece_from_id(parts.next()?.parse().ok()?)?;
    let rot = rot_from_id(parts.next()?.parse().ok()?)?;
    let x: i8 = parts.next()?.parse().ok()?;
    let y: i8 = parts.next()?.parse().ok()?;
    let should_hold = parts.next()? == "1";
    Some((Placement::new(piece, rot, x, y), should_hold))
}

/// Receives `rows_csv` (24 u16 integers separated by commas), `active_id` (0..7),
/// `hold_id` (-1 or 0..7), `next_csv` (up to 5 ids), `can_hold`, `style_str`.
/// Returns `Option<String>` in the format `"piece,rot,x,y,should_hold"` (e.g. `"2,2,4,1,0"`).
#[wasm_bindgen]
pub fn solve_midgame(
    rows_csv: &str,
    active_id: u8,
    hold_id: i8,
    next_csv: &str,
    can_hold: bool,
    style_str: &str,
) -> Option<String> {
    let mut rows = [0u16; BOARD_HEIGHT];
    for (i, tok) in rows_csv.split(',').enumerate() {
        if i >= BOARD_HEIGHT {
            break;
        }
        rows[i] = tok.trim().parse::<u16>().unwrap_or(0);
    }

    let active = piece_from_id(active_id)?;
    let hold = if hold_id >= 0 {
        piece_from_id(hold_id as u8)
    } else {
        None
    };

    let mut next_queue: Vec<Piece> = Vec::with_capacity(NEXT_QUEUE_LEN);
    if !next_csv.is_empty() {
        for tok in next_csv.split(',').take(NEXT_QUEUE_LEN) {
            if let Ok(id) = tok.trim().parse::<u8>() {
                if let Some(p) = piece_from_id(id) {
                    next_queue.push(p);
                }
            }
        }
    }

    let style = MidgameStyle::parse(style_str);
    let sug = best_move(
        &rows,
        active,
        hold,
        &next_queue,
        can_hold,
        style,
        SolverConfig::default(),
    )?;

    Some(format!(
        "{},{},{},{},{}",
        sug.target.piece as u8,
        sug.target.rot as u8,
        sug.target.x,
        sug.target.y,
        u8::from(sug.should_hold),
    ))
}

struct App {
    game: GameState,
    input: InputState,
    config: AppConfig,
    stats: StatsStore,
    audio: AudioEngine,
    document: Document,
    ctx: CanvasRenderingContext2d,
    last_time_ms: f64,
    start_time_ms: Option<f64>,
    worker: Option<Worker>,
    midgame_hint: Option<(Placement, bool)>,
    solve_req_id: u32,
    last_solve_sig: Option<u64>,
    streak: u32,
    reveal_hint_after_error: bool,
    flash_kind: FlashKind,
    flash_until_ms: f64,
    listening_bind: Option<BindAction>,
    menu_open: bool,
}

impl App {
    fn seed_now() -> u64 {
        (js_sys::Date::now() as u64) ^ ((js_sys::Math::random() * u32::MAX as f64) as u64)
    }

    fn pps(&self, now_ms: f64) -> f64 {
        match self.start_time_ms {
            Some(t0) if self.game.pieces_placed > 0 => {
                let secs = ((now_ms - t0) / 1000.0).max(0.05);
                self.game.pieces_placed as f64 / secs
            }
            _ => 0.0,
        }
    }

    fn solve_sig(&self) -> u64 {
        let mut h = DefaultHasher::new();
        self.game.board.rows.hash(&mut h);
        self.game.active.piece.hash(&mut h);
        self.game.hold.hash(&mut h);
        self.game.next_pieces(NEXT_QUEUE_LEN).hash(&mut h);
        self.game.can_hold.hash(&mut h);
        self.config.midgame_style.hash(&mut h);
        h.finish()
    }

    fn invalidate_solver(&mut self) {
        self.midgame_hint = None;
        self.last_solve_sig = None;
    }

    fn play_sfx(&mut self, sfx: Sfx) {
        self.audio
            .play(sfx, self.config.sfx_enabled, self.config.sfx_volume);
    }

    fn play_clear_sfx(&mut self, clear: Option<ClearInfo>) {
        if let Some(c) = clear {
            if c.t_spin != TSpinKind::None {
                self.play_sfx(Sfx::TSpin);
            } else if c.lines > 0 {
                self.play_sfx(Sfx::LineClear);
            }
        }
    }

    fn set_menu_open(&mut self, open: bool) {
        self.menu_open = open;
        if let Some(modal) = self.document.get_element_by_id("menu-modal") {
            if open {
                let _ = modal.class_list().remove_1("hidden");
            } else {
                let _ = modal.class_list().add_1("hidden");
            }
        }
        if open {
            self.input.clear_held();
            self.refresh_stats_ui();
        } else {
            self.listening_bind = None;
            self.refresh_bind_buttons();
        }
    }

    fn reset_feedback(&mut self) {
        self.streak = 0;
        self.reveal_hint_after_error = false;
        self.flash_kind = FlashKind::None;
        self.flash_until_ms = 0.0;
    }

    fn display_stat_target(&self) -> Option<(&'static str, &'static str, bool)> {
        match self.config.opener_id {
            OpenerId::Tki3 => Some(("tki3", "TKI-3", true)),
            OpenerId::Mko => Some(("mko", "MKO", true)),
            OpenerId::Pco => Some(("pco", "PCO", true)),
            OpenerId::None => match self.config.midgame_style {
                MidgameStyle::TSpinFreestyle => Some(("tspin", "T-Spin", false)),
                MidgameStyle::Lst73 => Some(("lst", "LST (7-3)", false)),
                MidgameStyle::Downstack => Some(("downstack", "Downstack", false)),
                MidgameStyle::Off => None,
            },
        }
    }

    fn refresh_stats_ui(&self) {
        let set_text = |id: &str, text: &str| {
            if let Some(el) = self.document.get_element_by_id(id) {
                el.set_text_content(Some(text));
            }
        };

        let Some((key, label, is_opener)) = self.display_stat_target() else {
            set_text("stat-strategy", "—");
            set_text("stat-accuracy", "—");
            set_text("stat-best-streak", "0");
            if let Some(row) = self.document.get_element_by_id("stat-completions-row") {
                let _ = row.class_list().add_1("hidden");
            }
            return;
        };

        let s = self.stats.get(key);
        let pct_text = if s.attempts > 0 {
            let pct = (s.hits as f64 / s.attempts as f64 * 100.0).round() as u32;
            format!("{pct}% ({}/{})", s.hits, s.attempts)
        } else {
            "0% (0/0)".into()
        };

        set_text("stat-strategy", label);
        set_text("stat-accuracy", &pct_text);
        set_text("stat-best-streak", &s.best_streak.to_string());
        if let Some(row) = self.document.get_element_by_id("stat-completions-row") {
            if is_opener {
                let _ = row.class_list().remove_1("hidden");
                set_text("stat-completions", &s.completions.to_string());
            } else {
                let _ = row.class_list().add_1("hidden");
            }
        }
        self.refresh_progress_table();
    }

    fn refresh_progress_table(&self) {
        let Some(tbody) = self.document.get_element_by_id("progress-table-body") else {
            return;
        };
        const ROWS: [(&str, &str, bool); 6] = [
            ("tki3", "TKI-3", true),
            ("mko", "MKO", true),
            ("pco", "PCO", true),
            ("tspin", "T-Spin", false),
            ("lst", "LST (7-3)", false),
            ("downstack", "Downstack", false),
        ];
        let mut html = String::new();
        for (key, label, is_opener) in ROWS {
            let s = self.stats.get(key);
            let pct = if s.attempts > 0 {
                format!("{}%", (s.hits as f64 / s.attempts as f64 * 100.0).round() as u32)
            } else {
                "—".into()
            };
            let comp = if is_opener {
                s.completions.to_string()
            } else {
                "—".into()
            };
            html.push_str(&format!(
                "<tr><td>{label}</td><td>{}/{}</td><td>{pct}</td><td>{}</td><td>{comp}</td></tr>",
                s.hits, s.attempts, s.best_streak
            ));
        }
        tbody.set_inner_html(&html);
    }

    fn refresh_bind_buttons(&self) {
        for action in BindAction::ALL {
            if let Some(btn) = self.document.get_element_by_id(action.element_id()) {
                if self.listening_bind == Some(action) {
                    btn.set_text_content(Some("..."));
                    let _ = btn.class_list().add_1("listening");
                } else {
                    btn.set_text_content(Some(&pretty_key(action.get(&self.config.binds))));
                    let _ = btn.class_list().remove_1("listening");
                }
            }
        }
    }

    fn dispatch_solve(&mut self) {
        let Some(ref worker) = self.worker else {
            return;
        };
        let sig = self.solve_sig();
        if self.last_solve_sig == Some(sig) {
            return;
        }
        self.last_solve_sig = Some(sig);
        self.midgame_hint = None;
        self.solve_req_id = self.solve_req_id.wrapping_add(1);

        let rows_csv = self
            .game
            .board
            .rows
            .iter()
            .map(|r| r.to_string())
            .collect::<Vec<_>>()
            .join(",");
        let active = self.game.active.piece as u8;
        let hold = self.game.hold.map(|p| p as i8).unwrap_or(-1);
        let next_csv = self
            .game
            .next_pieces(NEXT_QUEUE_LEN)
            .into_iter()
            .map(|p| (p as u8).to_string())
            .collect::<Vec<_>>()
            .join(",");

        let msg = js_sys::Object::new();
        let _ = js_sys::Reflect::set(&msg, &"id".into(), &JsValue::from(self.solve_req_id));
        let _ = js_sys::Reflect::set(&msg, &"rows".into(), &JsValue::from(rows_csv));
        let _ = js_sys::Reflect::set(&msg, &"active".into(), &JsValue::from(active));
        let _ = js_sys::Reflect::set(&msg, &"hold".into(), &JsValue::from(hold));
        let _ = js_sys::Reflect::set(&msg, &"next".into(), &JsValue::from(next_csv));
        let _ = js_sys::Reflect::set(&msg, &"canHold".into(), &JsValue::from(self.game.can_hold));
        let _ = js_sys::Reflect::set(
            &msg,
            &"style".into(),
            &JsValue::from(self.config.midgame_style.as_str()),
        );

        let _ = worker.post_message(&msg);
    }
}

fn spawn_worker(app: &Rc<RefCell<App>>) -> Option<Worker> {
    let opts = WorkerOptions::new();
    opts.set_type(WorkerType::Module);
    let worker = Worker::new_with_options("./worker.js", &opts).ok()?;

    let app_c = Rc::clone(app);
    let on_msg = Closure::<dyn FnMut(MessageEvent)>::new(move |e: MessageEvent| {
        let data = e.data();
        let Some(req_id) = js_sys::Reflect::get(&data, &JsValue::from_str("id"))
            .ok()
            .and_then(|v| v.as_f64())
            .map(|n| n as u32)
        else {
            return;
        };
        let mut st = app_c.borrow_mut();
        if req_id != st.solve_req_id {
            return;
        }
        let parsed = js_sys::Reflect::get(&data, &JsValue::from_str("result"))
            .ok()
            .and_then(|v| v.as_string())
            .and_then(|s| parse_suggestion(&s));
        st.midgame_hint = parsed;
    });
    worker.set_onmessage(Some(on_msg.as_ref().unchecked_ref()));
    on_msg.forget();
    Some(worker)
}

#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    // Inside a Web Worker there is no `window`; return silently so the same
    // WASM binary can be imported by both the main thread and `worker.js`.
    let Some(window) = web_sys::window() else {
        return Ok(());
    };
    let document = window.document().ok_or("no document")?;

    let canvas: HtmlCanvasElement = document
        .get_element_by_id("game-canvas")
        .ok_or("missing #game-canvas")?
        .dyn_into()?;
    canvas.set_width(renderer::CANVAS_W);
    canvas.set_height(renderer::CANVAS_H);

    let ctx: CanvasRenderingContext2d = canvas
        .get_context("2d")?
        .ok_or("no 2d context")?
        .dyn_into()?;

    let config = AppConfig::load();
    let stats = StatsStore::load();
    sync_inputs_from_config(&document, &config);

    let now = window.performance().map(|p| p.now()).unwrap_or(0.0);
    let initial_game =
        GameState::new_with_strategy(App::seed_now(), config.opener_id, config.bag_mode);
    let app = Rc::new(RefCell::new(App {
        game: initial_game,
        input: InputState::default(),
        config,
        stats,
        audio: AudioEngine::new(),
        document: document.clone(),
        ctx,
        last_time_ms: now,
        start_time_ms: None,
        worker: None,
        midgame_hint: None,
        solve_req_id: 0,
        last_solve_sig: None,
        streak: 0,
        reveal_hint_after_error: false,
        flash_kind: FlashKind::None,
        flash_until_ms: 0.0,
        listening_bind: None,
        menu_open: false,
    }));

    {
        let st = app.borrow();
        st.refresh_stats_ui();
        st.refresh_bind_buttons();
    }

    let worker = spawn_worker(&app);
    app.borrow_mut().worker = worker;

    // Keyboard listeners
    {
        let app_down = Rc::clone(&app);
        let perf = window.performance();
        let on_keydown = Closure::<dyn FnMut(KeyboardEvent)>::new(move |e: KeyboardEvent| {
            let mut st = app_down.borrow_mut();

            // Keybind remapping capture mode
            if let Some(action) = st.listening_bind {
                e.prevent_default();
                let code = e.code();
                if code != "Escape" {
                    action.set(&mut st.config.binds, code);
                    st.config.save();
                }
                st.listening_bind = None;
                st.refresh_bind_buttons();
                return;
            }

            let code = e.code();
            if code == "Escape" {
                if !e.repeat() {
                    e.prevent_default();
                    let next = !st.menu_open;
                    st.set_menu_open(next);
                }
                return;
            }

            if st.menu_open {
                return;
            }

            // Don't hijack typing in number/text inputs
            if let Some(target) = e.target().and_then(|t| t.dyn_into::<HtmlElement>().ok()) {
                let tag = target.tag_name();
                if tag == "INPUT" || tag == "SELECT" || tag == "TEXTAREA" {
                    return;
                }
            }
            if e.repeat() {
                e.prevent_default();
                return;
            }

            let prev_pieces = st.game.pieces_placed;
            let seed = App::seed_now();
            let cfg = st.config.clone();

            // Hard drop evaluation (unified Opener + Mid-game + Strict mode)
            if code == cfg.binds.hard_drop {
                e.prevent_default();
                let now_ms = perf.as_ref().map(|p| p.now()).unwrap_or(0.0);
                let opener_hint = st.game.current_hint().map(|h| (h.target, h.should_hold));
                let is_opener_target = opener_hint.is_some();
                let active_target = opener_hint.or_else(|| {
                    if !st.game.game_over && st.config.midgame_style != MidgameStyle::Off {
                        st.midgame_hint
                    } else {
                        None
                    }
                });
                let stat_key = if is_opener_target {
                    match st.config.opener_id {
                        OpenerId::None => None,
                        id => Some(id.as_str()),
                    }
                } else {
                    match st.config.midgame_style {
                        MidgameStyle::Off => None,
                        style => Some(style.as_str()),
                    }
                };

                if let Some((target, should_hold)) = active_target {
                    let drop_y = st.game.ghost_y();
                    let intended = Placement::new(
                        st.game.active.piece,
                        st.game.active.rot,
                        st.game.active.x,
                        drop_y,
                    );
                    let is_hit = !should_hold
                        && target.piece == intended.piece
                        && target.same_cells(intended);

                    if !is_hit && cfg.strict_mode {
                        st.flash_kind = FlashKind::Miss;
                        st.flash_until_ms = now_ms + 220.0;
                        st.streak = 0;
                        st.reveal_hint_after_error = true;
                        if let Some(key) = stat_key {
                            st.stats.record_miss(key);
                        }
                        st.play_sfx(Sfx::Miss);
                        st.refresh_stats_ui();
                        return;
                    }

                    let was_completed = st.game.opener_tracker.completed;
                    let ev = {
                        let App {
                            ref mut input,
                            ref mut game,
                            ..
                        } = *st;
                        input.on_key_down(&code, &cfg, game, seed)
                    };
                    if st.start_time_ms.is_none() && st.game.pieces_placed > prev_pieces {
                        st.start_time_ms = Some(now_ms);
                    }
                    if ev.hard_dropped {
                        st.play_sfx(Sfx::HardDrop);
                        st.play_clear_sfx(ev.clear);
                    }

                    if is_hit {
                        st.streak = st.streak.saturating_add(1);
                        st.reveal_hint_after_error = false;
                        st.flash_kind = FlashKind::Hit;
                        st.flash_until_ms = now_ms + 120.0;
                        let mut opener_done = false;
                        if let Some(key) = stat_key {
                            let streak = st.streak;
                            st.stats.record_hit(key, streak);
                            if !was_completed && st.game.opener_tracker.completed {
                                st.stats.record_completion(key);
                                opener_done = true;
                            }
                        }
                        if opener_done {
                            st.play_sfx(Sfx::OpenerComplete);
                        } else {
                            st.play_sfx(Sfx::Hit);
                        }
                    } else {
                        st.streak = 0;
                        st.reveal_hint_after_error = true;
                        st.flash_kind = FlashKind::Miss;
                        st.flash_until_ms = now_ms + 220.0;
                        if let Some(key) = stat_key {
                            st.stats.record_miss(key);
                        }
                        st.play_sfx(Sfx::Miss);
                    }
                    st.refresh_stats_ui();
                } else {
                    let ev = {
                        let App {
                            ref mut input,
                            ref mut game,
                            ..
                        } = *st;
                        input.on_key_down(&code, &cfg, game, seed)
                    };
                    if ev.hard_dropped {
                        st.play_sfx(Sfx::HardDrop);
                        st.play_clear_sfx(ev.clear);
                    }
                    if st.start_time_ms.is_none() && st.game.pieces_placed > prev_pieces {
                        st.start_time_ms = Some(now_ms);
                    }
                }
                return;
            }

            let ev = {
                let App {
                    ref mut input,
                    ref mut game,
                    ..
                } = *st;
                input.on_key_down(&code, &cfg, game, seed)
            };
            if ev.consumed {
                e.prevent_default();
                if ev.moved {
                    st.play_sfx(Sfx::Move);
                }
                if ev.rotated {
                    st.play_sfx(Sfx::Rotate);
                }
                if ev.held {
                    st.play_sfx(Sfx::Hold);
                }
                if code == cfg.binds.reset {
                    st.start_time_ms = None;
                    st.invalidate_solver();
                    st.reset_feedback();
                    st.refresh_stats_ui();
                } else if st.start_time_ms.is_none() && st.game.pieces_placed > prev_pieces {
                    st.start_time_ms = perf.as_ref().map(|p| p.now());
                }
            }
        });
        window.add_event_listener_with_callback("keydown", on_keydown.as_ref().unchecked_ref())?;
        on_keydown.forget();
    }

    {
        let app_up = Rc::clone(&app);
        let on_keyup = Closure::<dyn FnMut(KeyboardEvent)>::new(move |e: KeyboardEvent| {
            let mut st = app_up.borrow_mut();
            let cfg = st.config.clone();
            st.input.on_key_up(&e.code(), &cfg);
        });
        window.add_event_listener_with_callback("keyup", on_keyup.as_ref().unchecked_ref())?;
        on_keyup.forget();
    }

    // Handling, strategy, stats & keybind UI controls
    wire_handling_controls(&document, &app)?;

    // Main animation loop
    type RafCallback = Rc<RefCell<Option<Closure<dyn FnMut(f64)>>>>;
    let raf_cb: RafCallback = Rc::new(RefCell::new(None));
    let raf_cb_clone = Rc::clone(&raf_cb);
    let app_loop = Rc::clone(&app);
    let win_loop = window.clone();

    *raf_cb_clone.borrow_mut() = Some(Closure::new(move |now_ms: f64| {
        {
            let mut st = app_loop.borrow_mut();
            let dt = (now_ms - st.last_time_ms).clamp(0.0, 50.0);
            st.last_time_ms = now_ms;
            if !st.menu_open {
                let handling = st.config.handling.clone();
                let moved = {
                    let App {
                        ref mut input,
                        ref mut game,
                        ..
                    } = *st;
                    input.step(dt, &handling, game)
                };
                if moved {
                    st.play_sfx(Sfx::Move);
                }
            }

            let midgame_style = st.config.midgame_style;
            let active_target = if let Some(opener_hint) = st.game.current_hint() {
                // Opener takes immediate priority; clear any stale mid-game hint
                if st.midgame_hint.is_some() || st.last_solve_sig.is_some() {
                    st.invalidate_solver();
                }
                Some((opener_hint.target, opener_hint.should_hold))
            } else if !st.game.game_over && midgame_style != MidgameStyle::Off {
                st.dispatch_solve();
                st.midgame_hint
            } else {
                if st.midgame_hint.is_some() || st.last_solve_sig.is_some() {
                    st.invalidate_solver();
                }
                None
            };

            let visible_hint = match st.config.training_mode {
                TrainingMode::Guided => active_target,
                TrainingMode::HintOnError => {
                    if st.reveal_hint_after_error {
                        active_target
                    } else {
                        None
                    }
                }
                TrainingMode::Test => None,
            };

            let flash = if now_ms < st.flash_until_ms {
                st.flash_kind
            } else {
                FlashKind::None
            };

            let pps = st.pps(now_ms);
            let dpr = win_loop.device_pixel_ratio().clamp(1.0, 3.0);
            let css_w = (renderer::CANVAS_W as f64 * st.config.board_scale).round();
            let css_h = (renderer::CANVAS_H as f64 * st.config.board_scale).round();
            let sx = (css_w * dpr).round() / renderer::CANVAS_W as f64;
            let sy = (css_h * dpr).round() / renderer::CANVAS_H as f64;
            let _ = st.ctx.set_transform(sx, 0.0, 0.0, sy, 0.0, 0.0);
            renderer::render(
                &st.ctx,
                &st.game,
                &st.config,
                pps,
                visible_hint,
                st.streak,
                flash,
            );
        }
        let _ = win_loop.request_animation_frame(
            raf_cb.borrow().as_ref().unwrap().as_ref().unchecked_ref(),
        );
    }));

    window.request_animation_frame(
        raf_cb_clone
            .borrow()
            .as_ref()
            .unwrap()
            .as_ref()
            .unchecked_ref(),
    )?;

    Ok(())
}

fn apply_appearance_to_dom(doc: &Document, cfg: &AppConfig) {
    theme::apply_theme_to_dom(doc, cfg.theme);
    if let Some(root) = doc.document_element() {
        if let Ok(html) = root.dyn_into::<HtmlElement>() {
            let style = html.style();
            let _ = style.set_property("--board-scale", &format!("{:.2}", cfg.board_scale));
            let _ = style.set_property("--ui-scale", &format!("{:.2}", cfg.ui_scale));
        }
    }
    if let Some(canvas) = doc
        .get_element_by_id("game-canvas")
        .and_then(|e| e.dyn_into::<HtmlCanvasElement>().ok())
    {
        let dpr = web_sys::window()
            .map(|w| w.device_pixel_ratio().clamp(1.0, 3.0))
            .unwrap_or(1.0);
        let css_w = (renderer::CANVAS_W as f64 * cfg.board_scale).round();
        let css_h = (renderer::CANVAS_H as f64 * cfg.board_scale).round();
        let buf_w = (css_w * dpr).round() as u32;
        let buf_h = (css_h * dpr).round() as u32;
        if canvas.width() != buf_w || canvas.height() != buf_h {
            canvas.set_width(buf_w);
            canvas.set_height(buf_h);
        }
        if let Ok(html) = canvas.dyn_into::<HtmlElement>() {
            let style = html.style();
            let _ = style.set_property("width", &format!("{css_w}px"));
            let _ = style.set_property("height", &format!("{css_h}px"));
        }
    }
}

fn set_text_by_id(doc: &Document, id: &str, text: &str) {
    if let Some(el) = doc.get_element_by_id(id) {
        el.set_text_content(Some(text));
    }
}

fn sync_inputs_from_config(doc: &Document, cfg: &AppConfig) {
    let set_input = |id: &str, val: &str| {
        if let Some(el) = doc
            .get_element_by_id(id)
            .and_then(|e| e.dyn_into::<HtmlInputElement>().ok())
        {
            el.set_value(val);
        }
    };
    let set_check = |id: &str, checked: bool| {
        if let Some(el) = doc
            .get_element_by_id(id)
            .and_then(|e| e.dyn_into::<HtmlInputElement>().ok())
        {
            el.set_checked(checked);
        }
    };
    let set_select = |id: &str, val: &str| {
        if let Some(el) = doc
            .get_element_by_id(id)
            .and_then(|e| e.dyn_into::<HtmlSelectElement>().ok())
        {
            el.set_value(val);
        }
    };

    set_input("das-input", &format!("{}", cfg.handling.das_ms as i32));
    set_input("arr-input", &format!("{}", cfg.handling.arr_ms as i32));
    set_input("sdf-input", &format!("{}", cfg.handling.sdf as i32));
    set_check("gravity-toggle", cfg.handling.gravity_enabled);

    set_select("strategy-select", cfg.opener_id.as_str());
    set_select("bag-mode-select", cfg.bag_mode.as_str());
    set_select("midgame-select", cfg.midgame_style.as_str());
    set_select("training-mode-select", cfg.training_mode.as_str());
    set_check("strict-toggle", cfg.strict_mode);

    set_select("theme-select", cfg.theme.as_str());
    set_select("skin-select", cfg.skin.as_str());
    set_select("palette-select", cfg.palette.as_str());

    let grid_pct = (cfg.grid_opacity * 100.0).round() as i32;
    set_input("grid-opacity-input", &grid_pct.to_string());
    set_text_by_id(doc, "grid-opacity-value", &format!("{grid_pct}%"));

    let ghost_pct = (cfg.target_ghost_opacity * 100.0).round() as i32;
    set_input("ghost-opacity-input", &ghost_pct.to_string());
    set_text_by_id(doc, "ghost-opacity-value", &format!("{ghost_pct}%"));

    let scale_pct = (cfg.board_scale * 100.0).round() as i32;
    set_input("board-scale-input", &scale_pct.to_string());
    set_text_by_id(doc, "board-scale-value", &format!("{scale_pct}%"));

    let ui_scale_pct = (cfg.ui_scale * 100.0).round() as i32;
    set_input("ui-scale-input", &ui_scale_pct.to_string());
    set_text_by_id(doc, "ui-scale-value", &format!("{ui_scale_pct}%"));

    set_input("next-count-input", &cfg.next_count.to_string());
    set_text_by_id(doc, "next-count-value", &cfg.next_count.to_string());

    set_check("zen-toggle", cfg.zen_mode);
    set_check("sfx-toggle", cfg.sfx_enabled);

    let vol_pct = (cfg.sfx_volume * 100.0).round() as i32;
    set_input("sfx-volume-input", &vol_pct.to_string());
    set_text_by_id(doc, "sfx-volume-value", &format!("{vol_pct}%"));

    apply_appearance_to_dom(doc, cfg);
}

fn wire_handling_controls(doc: &Document, app: &Rc<RefCell<App>>) -> Result<(), JsValue> {
    if let Some(el) = doc
        .get_element_by_id("strategy-select")
        .and_then(|e| e.dyn_into::<HtmlSelectElement>().ok())
    {
        let app_c = Rc::clone(app);
        let el_c = el.clone();
        let cb = Closure::<dyn FnMut()>::new(move || {
            let opener = OpenerId::from_str(&el_c.value());
            let mut st = app_c.borrow_mut();
            st.config.opener_id = opener;
            let bag_mode = st.config.bag_mode;
            st.config.save();
            st.game.set_strategy(opener, bag_mode, App::seed_now());
            st.input.reset_timers();
            st.start_time_ms = None;
            st.invalidate_solver();
            st.reset_feedback();
            st.refresh_stats_ui();
            if let Some(h) = el_c.dyn_ref::<HtmlElement>() {
                let _ = h.blur();
            }
        });
        el.add_event_listener_with_callback("change", cb.as_ref().unchecked_ref())?;
        cb.forget();
    }

    if let Some(el) = doc
        .get_element_by_id("bag-mode-select")
        .and_then(|e| e.dyn_into::<HtmlSelectElement>().ok())
    {
        let app_c = Rc::clone(app);
        let el_c = el.clone();
        let cb = Closure::<dyn FnMut()>::new(move || {
            let bag_mode = BagMode::from_str(&el_c.value());
            let mut st = app_c.borrow_mut();
            st.config.bag_mode = bag_mode;
            let opener = st.config.opener_id;
            st.config.save();
            st.game.set_strategy(opener, bag_mode, App::seed_now());
            st.input.reset_timers();
            st.start_time_ms = None;
            st.invalidate_solver();
            st.reset_feedback();
            if let Some(h) = el_c.dyn_ref::<HtmlElement>() {
                let _ = h.blur();
            }
        });
        el.add_event_listener_with_callback("change", cb.as_ref().unchecked_ref())?;
        cb.forget();
    }

    if let Some(el) = doc
        .get_element_by_id("midgame-select")
        .and_then(|e| e.dyn_into::<HtmlSelectElement>().ok())
    {
        let app_c = Rc::clone(app);
        let el_c = el.clone();
        let cb = Closure::<dyn FnMut()>::new(move || {
            let style = MidgameStyle::parse(&el_c.value());
            let mut st = app_c.borrow_mut();
            st.config.midgame_style = style;
            st.config.save();
            st.invalidate_solver();
            st.refresh_stats_ui();
            if let Some(h) = el_c.dyn_ref::<HtmlElement>() {
                let _ = h.blur();
            }
        });
        el.add_event_listener_with_callback("change", cb.as_ref().unchecked_ref())?;
        cb.forget();
    }

    if let Some(el) = doc
        .get_element_by_id("training-mode-select")
        .and_then(|e| e.dyn_into::<HtmlSelectElement>().ok())
    {
        let app_c = Rc::clone(app);
        let el_c = el.clone();
        let cb = Closure::<dyn FnMut()>::new(move || {
            let mode = TrainingMode::parse(&el_c.value());
            let mut st = app_c.borrow_mut();
            st.config.training_mode = mode;
            st.reveal_hint_after_error = false;
            st.config.save();
            if let Some(h) = el_c.dyn_ref::<HtmlElement>() {
                let _ = h.blur();
            }
        });
        el.add_event_listener_with_callback("change", cb.as_ref().unchecked_ref())?;
        cb.forget();
    }

    if let Some(el) = doc
        .get_element_by_id("strict-toggle")
        .and_then(|e| e.dyn_into::<HtmlInputElement>().ok())
    {
        let app_c = Rc::clone(app);
        let el_c = el.clone();
        let cb = Closure::<dyn FnMut()>::new(move || {
            let mut st = app_c.borrow_mut();
            st.config.strict_mode = el_c.checked();
            st.config.save();
            if let Some(h) = el_c.dyn_ref::<HtmlElement>() {
                let _ = h.blur();
            }
        });
        el.add_event_listener_with_callback("change", cb.as_ref().unchecked_ref())?;
        cb.forget();
    }

    let bind_num = |id: &str, setter: fn(&mut AppConfig, f64)| -> Result<(), JsValue> {
        if let Some(el) = doc
            .get_element_by_id(id)
            .and_then(|e| e.dyn_into::<HtmlInputElement>().ok())
        {
            let app_c = Rc::clone(app);
            let el_c = el.clone();
            let cb = Closure::<dyn FnMut()>::new(move || {
                if let Ok(val) = el_c.value().parse::<f64>() {
                    let mut st = app_c.borrow_mut();
                    setter(&mut st.config, val);
                    st.config.save();
                }
            });
            el.add_event_listener_with_callback("change", cb.as_ref().unchecked_ref())?;
            cb.forget();
        }
        Ok(())
    };

    bind_num("das-input", |c, v| c.handling.das_ms = v.clamp(0.0, 500.0))?;
    bind_num("arr-input", |c, v| c.handling.arr_ms = v.clamp(0.0, 200.0))?;
    bind_num("sdf-input", |c, v| c.handling.sdf = v.clamp(0.0, 60.0))?;

    if let Some(el) = doc
        .get_element_by_id("gravity-toggle")
        .and_then(|e| e.dyn_into::<HtmlInputElement>().ok())
    {
        let app_c = Rc::clone(app);
        let el_c = el.clone();
        let cb = Closure::<dyn FnMut()>::new(move || {
            let mut st = app_c.borrow_mut();
            st.config.handling.gravity_enabled = el_c.checked();
            st.config.save();
            if let Some(h) = el_c.dyn_ref::<HtmlElement>() {
                let _ = h.blur();
            }
        });
        el.add_event_listener_with_callback("change", cb.as_ref().unchecked_ref())?;
        cb.forget();
    }

    if let Some(btn) = doc.get_element_by_id("btn-reset") {
        let app_c = Rc::clone(app);
        let btn_c = btn.clone();
        let cb = Closure::<dyn FnMut()>::new(move || {
            let mut st = app_c.borrow_mut();
            st.game.reset(App::seed_now());
            st.input.reset_timers();
            st.start_time_ms = None;
            st.invalidate_solver();
            st.reset_feedback();
            st.refresh_stats_ui();
            if let Some(h) = btn_c.dyn_ref::<HtmlElement>() {
                let _ = h.blur();
            }
        });
        btn.add_event_listener_with_callback("click", cb.as_ref().unchecked_ref())?;
        cb.forget();
    }

    if let Some(btn) = doc.get_element_by_id("btn-undo") {
        let app_c = Rc::clone(app);
        let btn_c = btn.clone();
        let cb = Closure::<dyn FnMut()>::new(move || {
            let mut st = app_c.borrow_mut();
            st.game.undo();
            st.invalidate_solver();
            if let Some(h) = btn_c.dyn_ref::<HtmlElement>() {
                let _ = h.blur();
            }
        });
        btn.add_event_listener_with_callback("click", cb.as_ref().unchecked_ref())?;
        cb.forget();
    }

    if let Some(btn) = doc.get_element_by_id("btn-reset-stats") {
        let app_c = Rc::clone(app);
        let btn_c = btn.clone();
        let cb = Closure::<dyn FnMut()>::new(move || {
            let mut st = app_c.borrow_mut();
            st.stats.reset_all();
            st.streak = 0;
            st.refresh_stats_ui();
            if let Some(h) = btn_c.dyn_ref::<HtmlElement>() {
                let _ = h.blur();
            }
        });
        btn.add_event_listener_with_callback("click", cb.as_ref().unchecked_ref())?;
        cb.forget();
    }

    // Keybind remapping buttons
    for action in BindAction::ALL {
        if let Some(btn) = doc.get_element_by_id(action.element_id()) {
            let app_c = Rc::clone(app);
            let btn_c = btn.clone();
            let cb = Closure::<dyn FnMut()>::new(move || {
                let mut st = app_c.borrow_mut();
                st.listening_bind = Some(action);
                st.refresh_bind_buttons();
                if let Some(h) = btn_c.dyn_ref::<HtmlElement>() {
                    let _ = h.blur();
                }
            });
            btn.add_event_listener_with_callback("click", cb.as_ref().unchecked_ref())?;
            cb.forget();
        }
    }

    if let Some(btn) = doc.get_element_by_id("btn-default-binds") {
        let app_c = Rc::clone(app);
        let btn_c = btn.clone();
        let cb = Closure::<dyn FnMut()>::new(move || {
            let mut st = app_c.borrow_mut();
            st.config.binds = KeyBinds::default();
            st.config.save();
            st.listening_bind = None;
            st.refresh_bind_buttons();
            if let Some(h) = btn_c.dyn_ref::<HtmlElement>() {
                let _ = h.blur();
            }
        });
        btn.add_event_listener_with_callback("click", cb.as_ref().unchecked_ref())?;
        cb.forget();
    }

    // Modal open / close
    if let Some(btn) = doc.get_element_by_id("btn-menu") {
        let app_c = Rc::clone(app);
        let btn_c = btn.clone();
        let cb = Closure::<dyn FnMut()>::new(move || {
            let mut st = app_c.borrow_mut();
            let next = !st.menu_open;
            st.set_menu_open(next);
            if let Some(h) = btn_c.dyn_ref::<HtmlElement>() {
                let _ = h.blur();
            }
        });
        btn.add_event_listener_with_callback("click", cb.as_ref().unchecked_ref())?;
        cb.forget();
    }

    for close_id in ["btn-menu-close", "menu-backdrop"] {
        if let Some(el) = doc.get_element_by_id(close_id) {
            let app_c = Rc::clone(app);
            let cb = Closure::<dyn FnMut()>::new(move || {
                app_c.borrow_mut().set_menu_open(false);
            });
            el.add_event_listener_with_callback("click", cb.as_ref().unchecked_ref())?;
            cb.forget();
        }
    }

    // Modal tabs
    const TABS: [&str; 5] = ["strategy", "handling", "controls", "appearance", "progress"];
    for active_tab in TABS {
        let selector = format!("[data-tab=\"{active_tab}\"]");
        if let Ok(Some(btn)) = doc.query_selector(&selector) {
            let doc_c = doc.clone();
            let app_c = Rc::clone(app);
            let cb = Closure::<dyn FnMut()>::new(move || {
                for tab in TABS {
                    if let Ok(Some(b)) = doc_c.query_selector(&format!("[data-tab=\"{tab}\"]")) {
                        let _ = b.class_list().remove_1("active");
                    }
                    if let Some(p) = doc_c.get_element_by_id(&format!("tab-{tab}")) {
                        let _ = p.class_list().remove_1("active");
                    }
                }
                if let Ok(Some(b)) = doc_c.query_selector(&format!("[data-tab=\"{active_tab}\"]")) {
                    let _ = b.class_list().add_1("active");
                }
                if let Some(p) = doc_c.get_element_by_id(&format!("tab-{active_tab}")) {
                    let _ = p.class_list().add_1("active");
                }
                if active_tab == "progress" {
                    app_c.borrow().refresh_stats_ui();
                }
            });
            btn.add_event_listener_with_callback("click", cb.as_ref().unchecked_ref())?;
            cb.forget();
        }
    }

    // Handling presets
    let presets: [(&str, f64, f64, f64); 3] = [
        ("preset-tetrio", 133.0, 10.0, 0.0),
        ("preset-jstris", 115.0, 0.0, 0.0),
        ("preset-zero-arr", 100.0, 0.0, 0.0),
    ];
    for (id, das, arr, sdf) in presets {
        if let Some(btn) = doc.get_element_by_id(id) {
            let app_c = Rc::clone(app);
            let btn_c = btn.clone();
            let cb = Closure::<dyn FnMut()>::new(move || {
                let mut st = app_c.borrow_mut();
                st.config.handling.das_ms = das;
                st.config.handling.arr_ms = arr;
                st.config.handling.sdf = sdf;
                st.config.save();
                sync_inputs_from_config(&st.document, &st.config);
                if let Some(h) = btn_c.dyn_ref::<HtmlElement>() {
                    let _ = h.blur();
                }
            });
            btn.add_event_listener_with_callback("click", cb.as_ref().unchecked_ref())?;
            cb.forget();
        }
    }

    // Appearance selects
    if let Some(el) = doc
        .get_element_by_id("theme-select")
        .and_then(|e| e.dyn_into::<HtmlSelectElement>().ok())
    {
        let app_c = Rc::clone(app);
        let el_c = el.clone();
        let cb = Closure::<dyn FnMut()>::new(move || {
            if let Some(theme) = ColorTheme::parse(&el_c.value()) {
                let mut st = app_c.borrow_mut();
                st.config.theme = theme;
                st.config.save();
                theme::apply_theme_to_dom(&st.document, theme);
            }
        });
        el.add_event_listener_with_callback("change", cb.as_ref().unchecked_ref())?;
        cb.forget();
    }

    if let Some(el) = doc
        .get_element_by_id("skin-select")
        .and_then(|e| e.dyn_into::<HtmlSelectElement>().ok())
    {
        let app_c = Rc::clone(app);
        let el_c = el.clone();
        let cb = Closure::<dyn FnMut()>::new(move || {
            if let Some(skin) = BlockSkin::parse(&el_c.value()) {
                let mut st = app_c.borrow_mut();
                st.config.skin = skin;
                st.config.save();
            }
        });
        el.add_event_listener_with_callback("change", cb.as_ref().unchecked_ref())?;
        cb.forget();
    }

    if let Some(el) = doc
        .get_element_by_id("palette-select")
        .and_then(|e| e.dyn_into::<HtmlSelectElement>().ok())
    {
        let app_c = Rc::clone(app);
        let el_c = el.clone();
        let cb = Closure::<dyn FnMut()>::new(move || {
            if let Some(palette) = PiecePalette::parse(&el_c.value()) {
                let mut st = app_c.borrow_mut();
                st.config.palette = palette;
                st.config.save();
            }
        });
        el.add_event_listener_with_callback("change", cb.as_ref().unchecked_ref())?;
        cb.forget();
    }

    // Appearance & audio sliders
    let bind_range = |id: &str,
                      value_id: &'static str,
                      suffix: &'static str,
                      setter: fn(&mut AppConfig, f64, &Document)|
     -> Result<(), JsValue> {
        if let Some(el) = doc
            .get_element_by_id(id)
            .and_then(|e| e.dyn_into::<HtmlInputElement>().ok())
        {
            let app_c = Rc::clone(app);
            let el_c = el.clone();
            let cb = Closure::<dyn FnMut()>::new(move || {
                if let Ok(val) = el_c.value().parse::<f64>() {
                    let mut st = app_c.borrow_mut();
                    let doc_c = st.document.clone();
                    setter(&mut st.config, val, &doc_c);
                    set_text_by_id(&doc_c, value_id, &format!("{}{}", val.round() as i32, suffix));
                    st.config.save();
                }
            });
            el.add_event_listener_with_callback("input", cb.as_ref().unchecked_ref())?;
            cb.forget();
        }
        Ok(())
    };

    bind_range("grid-opacity-input", "grid-opacity-value", "%", |c, v, _| {
        c.grid_opacity = (v / 100.0).clamp(0.0, 1.0);
    })?;
    bind_range("ghost-opacity-input", "ghost-opacity-value", "%", |c, v, _| {
        c.target_ghost_opacity = (v / 100.0).clamp(0.10, 0.80);
    })?;
    bind_range("board-scale-input", "board-scale-value", "%", |c, v, doc| {
        c.board_scale = (v / 100.0).clamp(0.75, 2.00);
        apply_appearance_to_dom(doc, c);
    })?;
    bind_range("ui-scale-input", "ui-scale-value", "%", |c, v, doc| {
        c.ui_scale = (v / 100.0).clamp(0.85, 1.60);
        apply_appearance_to_dom(doc, c);
    })?;
    bind_range("next-count-input", "next-count-value", "", |c, v, _| {
        c.next_count = (v.round() as usize).clamp(1, 5);
    })?;
    bind_range("sfx-volume-input", "sfx-volume-value", "%", |c, v, _| {
        c.sfx_volume = (v / 100.0).clamp(0.0, 1.0);
    })?;

    if let Some(el) = doc
        .get_element_by_id("zen-toggle")
        .and_then(|e| e.dyn_into::<HtmlInputElement>().ok())
    {
        let app_c = Rc::clone(app);
        let el_c = el.clone();
        let cb = Closure::<dyn FnMut()>::new(move || {
            let mut st = app_c.borrow_mut();
            st.config.zen_mode = el_c.checked();
            st.config.save();
        });
        el.add_event_listener_with_callback("change", cb.as_ref().unchecked_ref())?;
        cb.forget();
    }

    if let Some(el) = doc
        .get_element_by_id("sfx-toggle")
        .and_then(|e| e.dyn_into::<HtmlInputElement>().ok())
    {
        let app_c = Rc::clone(app);
        let el_c = el.clone();
        let cb = Closure::<dyn FnMut()>::new(move || {
            let mut st = app_c.borrow_mut();
            st.config.sfx_enabled = el_c.checked();
            st.config.save();
        });
        el.add_event_listener_with_callback("change", cb.as_ref().unchecked_ref())?;
        cb.forget();
    }

    // Export / Import config
    if let Some(btn) = doc.get_element_by_id("btn-export-config") {
        let app_c = Rc::clone(app);
        let doc_c = doc.clone();
        let cb = Closure::<dyn FnMut()>::new(move || {
            let serialized = app_c.borrow().config.serialize_with_sep(';');
            if let Some(input) = doc_c
                .get_element_by_id("config-io-input")
                .and_then(|e| e.dyn_into::<HtmlInputElement>().ok())
            {
                input.set_value(&serialized);
                input.select();
            }
            if let Some(win) = web_sys::window() {
                if let Ok(nav) = js_sys::Reflect::get(&win, &"navigator".into()) {
                    if let Ok(clip) = js_sys::Reflect::get(&nav, &"clipboard".into()) {
                        if let Ok(write_fn) = js_sys::Reflect::get(&clip, &"writeText".into()) {
                            if let Ok(func) = write_fn.dyn_into::<js_sys::Function>() {
                                let _ = func.call1(&clip, &JsValue::from_str(&serialized));
                            }
                        }
                    }
                }
            }
        });
        btn.add_event_listener_with_callback("click", cb.as_ref().unchecked_ref())?;
        cb.forget();
    }

    if let Some(btn) = doc.get_element_by_id("btn-import-config") {
        let app_c = Rc::clone(app);
        let doc_c = doc.clone();
        let cb = Closure::<dyn FnMut()>::new(move || {
            let Some(input) = doc_c
                .get_element_by_id("config-io-input")
                .and_then(|e| e.dyn_into::<HtmlInputElement>().ok())
            else {
                return;
            };
            let raw = input.value();
            if raw.trim().is_empty() {
                return;
            }
            let new_cfg = AppConfig::parse_from(&raw);
            let mut st = app_c.borrow_mut();
            let strategy_changed = st.config.opener_id != new_cfg.opener_id
                || st.config.bag_mode != new_cfg.bag_mode;
            st.config = new_cfg;
            st.config.save();
            sync_inputs_from_config(&st.document, &st.config);
            if strategy_changed {
                let opener = st.config.opener_id;
                let bag = st.config.bag_mode;
                st.game.set_strategy(opener, bag, App::seed_now());
                st.input.reset_timers();
                st.start_time_ms = None;
                st.reset_feedback();
            }
            st.invalidate_solver();
            st.refresh_stats_ui();
            st.refresh_bind_buttons();
        });
        btn.add_event_listener_with_callback("click", cb.as_ref().unchecked_ref())?;
        cb.forget();
    }

    Ok(())
}
