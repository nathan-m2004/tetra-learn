# Plano de Implementação — Fase 3 (Solver Mid-game em Web Worker)

Este documento é um guia autocontido para implementar a **Fase 3** do `tetra-learn` em Rust/WASM.
Leia `docs/architecture.md`, `docs/strategies.md` e os arquivos em `crates/core/src/` e `crates/web/src/` antes de editar.

---

## 0. Regras do Projeto & Convenções Críticas
- **Zero dependências externas** em `crates/core` (sem `serde`, sem `rand`, sem `rayon`).
- **Sem `serde` em `crates/web`:** para manter o `.wasm` enxuto (~100–130KB), serialize a troca com o Web Worker usando tipos primitivos / strings compactas (ex.: `"x,y,rot,piece,hold"`).
- **Sistema de coordenadas de `crates/core`:** `x: 0..10`, `y: 0..24` (bottom-up, `y = 0` é o chão).
- **Build & Validação obrigatória ao final:**
  1. `cargo test -p tetra-core` (todos os testes passando, 0 warnings).
  2. `wasm-pack build crates/web --target web --out-dir ../../web/pkg --release` (0 erros).

---

## 1. Módulo `crates/core/src/solver/`

Criar o módulo `crates/core/src/solver/` com 4 arquivos e exportar em `crates/core/src/lib.rs`:
- `crates/core/src/solver/mod.rs` — tipos públicos (`MidgameStyle`, `SolverConfig`, `SolverSuggestion`) e fachada `best_move(...)`.
- `crates/core/src/solver/movegen.rs` — gerador de movimentos com reachability (BFS em SRS+).
- `crates/core/src/solver/eval.rs` — extração de features em bitboard e funções heurísticas dos 3 perfis.
- `crates/core/src/solver/search.rs` — beam search com suporte a `Hold` + fila `Next`.

### 1.1 Tipos Públicos (`solver/mod.rs`)
```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MidgameStyle {
    Off,
    TSpinFreestyle,
    Lst73,
    Downstack,
}

impl MidgameStyle {
    pub const fn as_str(self) -> &'static str { /* "off", "tspin", "lst", "downstack" */ }
    pub fn parse(s: &str) -> Self { /* ... */ }
    pub const fn label(self) -> &'static str { /* "Free Play", "T-Spin", "LST 7-3", "Downstack" */ }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SolverConfig {
    pub beam_width: usize, // padrão: 24
    pub depth: usize,      // padrão: 4 (peças à frente)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SolverSuggestion {
    pub target: Placement,
    pub should_hold: bool,
    pub score: i32,
}
```

### 1.2 Move Generator com Reachability (`solver/movegen.rs`)
Não basta listar hard drops retos — o solver **precisa encontrar T-Spins, spins e tucks por baixo de overhangs**.

```rust
#[derive(Debug, Clone, Copy)]
pub struct CandidateMove {
    pub placement: Placement,
    pub t_spin: TSpinKind,
}

pub fn generate_moves(rows: &[u16; BOARD_HEIGHT], piece: Piece) -> Vec<CandidateMove>
```

**Algoritmo (BFS leve em stack):**
1. Começar em `(SPAWN_X, SPAWN_Y, Rotation::North)` (se colidir no spawn, retornar `Vec::new()`).
2. Usar matriz fixa de visitados `visited: [u8; BOARD_WIDTH * BOARD_HEIGHT]` onde os 4 bits menos significativos representam as 4 rotações (`1 << (rot as u8)`).
   - Para distinguir estados alcançados via rotação (necessário para `TSpinKind` da peça `T`), guardar também `visited_rot` ou rastrear `(x, y, rot, last_was_rot, kick_idx)` na fila BFS (para `Piece::T` permitir revisitar uma posição final se chegou por rotação com `TSpinKind::Full` maior que `None`).
3. De cada estado `(x, y, rot)`, explorar:
   - `x - 1`, `x + 1` (se livre → `last_was_rot = false`)
   - `y - 1` (soft drop, se livre → `last_was_rot = false`)
   - `RotateDir::Cw`, `RotateDir::Ccw`, `RotateDir::Flip180` usando `crate::srs::kick_table(piece, rot, to)` (se livre → `last_was_rot = true`, `kick_idx = idx`)
4. Sempre que um estado alcançável estiver apoiado (`collides_rows(rows, piece, rot, x, y - 1) == true`):
   - Registrar como `CandidateMove` (deduplicando por células ocupadas `same_cells`, mas sempre mantendo a versão com maior `TSpinKind` se houver empate!).
   - Otimização útil: para peças que não são `T` e estão acima da linha máxima do board (`y > max_board_height + 2`), pular direto com `hard_drop_y` antes de expandir movimentos finos, reduzindo drasticamente o BFS.

### 1.3 Bitboard Fast-Lock & Avaliação Heurística (`solver/eval.rs`)
Implementar `lock_rows(rows: &[u16; BOARD_HEIGHT], placement: Placement) -> ([u16; BOARD_HEIGHT], u8)` operando **só em `[u16; 24]`** (48 bytes na stack, sem copiar `Board::colors`!).

Extrair features bitwise rápidas:
- `heights: [u8; 10]` (altura de cada coluna `0..=24`)
- `max_height: i32`
- `bumpiness: i32` (`Σ |h[i] - h[i+1]|`)
- `holes: i32` (células vazias abaixo da altura da coluna)
- `covered_cells: i32` (quantidade de blocos sólidos acima de buracos — crucial para Downstack)
- `row_transitions: i32` e `col_transitions: i32`
- `t_spin_cavity_score(rows, heights) -> i32`: detecta padrão de cavidade TSD (coluna `c` mais baixa que `c-1` e `c+1`, espaço 3-wide acima e overhang em `(c-1, y+2)` ou `(c+1, y+2)`).

**Perfis Heurísticos (`evaluate(rows, lines_cleared, t_spin, b2b, combo, style) -> i32`):**
- **`TSpinFreestyle`:**
  - Bônus alto para `TSpinKind::Full` (especialmente TSD `lines == 2` e TST `lines == 3`), B2B, Quad (`lines == 4`) e `t_spin_cavity_score`.
  - Penalidade moderada-alta para `holes` e `covered_cells`, leve penalidade para `lines == 1..3` sem T-Spin (para não desperdiçar T-Spin/B2B sem necessidade, salvo quando altura está alta).
- **`Lst73`:**
  - Incentiva poço limpo nas colunas da direita (`col 7, 8 ou 9`, especialmente `col 7` ou `col 9`) e stack plano/sem buracos nas 7 colunas da esquerda (`0..7`).
  - Penalidade forte para `holes`, `bumpiness` nas colunas `0..7` e blocos obstruindo o poço.
  - Bônus para `TSpinKind::Full` (TSD) e Quad (`lines == 4`).
- **`Downstack`:**
  - Penalidade muito forte para `holes`, `covered_cells`, `max_height` e `row_transitions`.
  - Bônus forte para limpar linhas que reduzam `holes` e `max_height` (mesmo Singles/Doubles são bem-vindos para cavar rápido).

### 1.4 Beam Search (`solver/search.rs`)
```rust
pub fn best_move(
    rows: &[u16; BOARD_HEIGHT],
    active: Piece,
    hold: Option<Piece>,
    next_queue: &[Piece],
    can_hold: bool,
    style: MidgameStyle,
    cfg: SolverConfig,
) -> Option<SolverSuggestion>
```
- Cada nó da beam guarda:
  - `rows: [u16; BOARD_HEIGHT]`
  - `hold: Option<Piece>`
  - `b2b: bool`
  - `combo: i32`
  - `accumulated_clear_score: i32`
  - `root_move: Option<(Placement, bool)>` (a jogada do ply 0 que originou este ramo)
  - `total_score: i32`
- Em cada ply `d = 0..depth`:
  - Peça atual vem da fila (`active` no ply 0, `next_queue[d - 1]` nos seguintes).
  - Expande jogando a peça atual diretamente E (se `can_hold` no ply 0 ou sempre em plies `>= 1`) usando `Hold` (trocando com `hold` ou puxando a próxima peça da fila quando `hold == None`).
  - Mantém os `cfg.beam_width` melhores nós ordenados por `total_score` decrescente (deduplicando por `(rows, hold)` para evitar desperdício de beam).
- Retorna o `root_move` do nó com maior `total_score` no último ply alcançado.

---

## 2. Testes Unitários Obrigatórios (`crates/core/tests/solver_tests.rs`)

1. **`movegen_finds_t_spin_under_overhang`:**
   - Montar um board com cavidade TSD real e overhang (onde `T South` NÃO pode cair reto em hard drop).
   - Chamar `generate_moves(&board.rows, Piece::T)` e verificar que existe um `CandidateMove` com `placement == T South (slot)` e `t_spin == TSpinKind::Full`.
2. **`tspin_profile_takes_ready_tsd`:**
   - No mesmo board de cavidade TSD:
     - Caso A: `active = Piece::T` → `best_move(..., MidgameStyle::TSpinFreestyle, ...)` escolhe o TSD com `should_hold == false`.
     - Caso B: `active = Piece::O`, `hold = Some(Piece::T)` → escolhe o TSD com `should_hold == true`!
3. **`downstack_profile_clears_buried_hole`:**
   - Montar board com 1 buraco na linha 0 coberto pela linha 1 quase cheia (faltando só uma peça `I` ou `O` para limpar a linha 1 e destampar o buraco).
   - Verificar que `MidgameStyle::Downstack` escolhe a jogada que limpa a linha e reduz `covered_cells`.
4. **`lst_profile_avoids_holes_on_empty_board`:**
   - Em board vazio com uma fila de 6 peças, verificar que `MidgameStyle::Lst73` escolhe uma jogada sem criar buracos (`holes == 0`).
5. **`solver_self_play_15_pieces_all_styles`:**
   - Para cada um dos 3 estilos (`TSpinFreestyle`, `Lst73`, `Downstack`), simular 15 jogadas consecutivas seguindo `best_move` em um `GameState` real e verificar que nenhuma jogada colide, todas são suportadas e o loop termina sem panic.

---

## 3. Integração Web Worker + Transição Opener → Mid-game (`crates/web` + `web/`)

### 3.1 Export WASM para o Worker (`crates/web/src/lib.rs`)
Adicionar função exportada sem dependência de DOM (pode ser chamada dentro do Web Worker):
```rust
/// Recebe `rows_csv` (24 inteiros u16 separados por vírgula), `active_id` (0..7),
/// `hold_id` (-1 ou 0..7), `next_csv` (até 5 ids), `can_hold`, `style_str`.
/// Retorna `Option<String>` no formato `"piece,rot,x,y,should_hold"` (ex: `"2,2,4,1,0"`).
#[wasm_bindgen]
pub fn solve_midgame(
    rows_csv: &str,
    active_id: u8,
    hold_id: i8,
    next_csv: &str,
    can_hold: bool,
    style_str: &str,
) -> Option<String>
```
> **Atenção:** Como `#[wasm_bindgen(start)]` roda automaticamente ao importar o módulo WASM, **garantir que `start()` retorne `Ok(())` silenciosamente se `web_sys::window()` for `None`** (pois dentro de um Web Worker não existe `window`!). Assim o mesmo binário `.wasm` serve tanto para a thread principal quanto para o Web Worker, sem duplicar payload!

### 3.2 Web Worker (`web/worker.js`)
Criar `web/worker.js` (~25 linhas):
- Importa `init, { solve_midgame }` de `./pkg/tetra_web.js`.
- Inicializa o WASM uma única vez (`const ready = init();`).
- Em `self.onmessage = async (e) => { await ready; const { id, rows, active, hold, next, canHold, style } = e.data; const result = solve_midgame(rows, active, hold, next, canHold, style); self.postMessage({ id, result }); };`.

### 3.3 Bridge na Thread Principal (`crates/web/src/lib.rs` + `config.rs` + `renderer.rs`)
- Habilitar feature `"Worker"`, `"WorkerOptions"`, `"WorkerType"`, `"MessageEvent"` no `web-sys` em `crates/web/Cargo.toml`.
- Adicionar `pub midgame_style: MidgameStyle` em `AppConfig` (padrão `MidgameStyle::TSpinFreestyle`, salvo em `localStorage`).
- Na struct `App`:
  - `worker: Option<web_sys::Worker>`
  - `midgame_hint: Option<(Placement, bool)>`
  - `solve_req_id: u32`
  - `last_board_sig: u64` (ou flag `needs_solve: bool` marcada sempre que o estado muda via `hard_drop`, `hold`, `undo`, `reset` ou troca de estratégia).
- **Regra de prioridade do ghost:**
  1. Se `game.current_hint()` retornar `Some(opener_hint)` → renderiza o opener imediatamente (`<1ms`), limpa `midgame_hint` e **não** dispara o worker.
  2. Se `game.current_hint()` retornar `None` e `config.midgame_style != MidgameStyle::Off` → dispara mensagem pro worker com `solve_req_id += 1`; ao receber resposta com `id == solve_req_id`, atualiza `midgame_hint` e renderiza o target ghost!
- **UI (`web/index.html`):**
  - No card **"Estratégia"**, adicionar `<select id="midgame-select">` com opções:
    - `tspin` → `T-Spin / Freestyle` (selected)
    - `lst` → `LST (7-3)`
    - `downstack` → `Downstack`
    - `off` → `Desligado`
  - No `renderer.rs`, exibir transição limpa no topo do board: ex. `"TKI-3 ✓ → T-Spin"` quando o opener completou e o mid-game assumiu.

---

## 4. Checklist Final de Entrega
- [ ] `cargo test -p tetra-core` passando 100% (incluindo todos os 5 testes do solver)
- [ ] `wasm-pack build crates/web --target web --out-dir ../../web/pkg --release` sem erros
- [ ] Verificar que `start()` não dá erro dentro do Web Worker (`window()` ausente)
- [ ] Atualizar checklist da Fase 3 em `docs/roadmap.md`
- [ ] Commitar e dar `git push` na branch `feat/phase-3-midgame-solver`
