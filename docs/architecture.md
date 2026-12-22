# Arquitetura

## Visão Geral
O `tetra-learn` é um **Cargo workspace** dividido em duas crates para isolar completamente a lógica pura de Tetris/solver da camada de navegador:

```text
tetra-learn/
├── Cargo.toml
├── crates/
│   ├── core/          # Rust puro (zero deps web, testável com `cargo test`)
│   │   ├── board.rs       # Bitboard ([u16; 24], 10 bits por linha) + detecção de T-Spin
│   │   ├── srs.rs         # SRS+ completo (CW, CCW, 180° + wall kicks)
│   │   ├── bag.rs         # 7-bag puro + 7-bag filtrado por opener (c/ espelhamento)
│   │   ├── game.rs        # Estado da partida, Hold, Next 5, Undo stack, métricas
│   │   ├── openers/       # Engine determinística de openers (TKI-3, MKO, PCO)
│   │   └── solver/        # Move generator (reachability) + beam search de mid-game
│   └── web/           # `wasm-bindgen` + `web-sys`
│       ├── renderer.rs    # Canvas 2D (60–144fps)
│       ├── input.rs       # Loop de handling (DAS / ARR / SDF) + keybinds
│       ├── worker.rs      # Bridge com Web Worker WASM para o solver
│       └── storage.rs     # Persistência em localStorage
└── web/               # Shell estático mínimo (index.html, style.css, worker bootstrap)
```

## Decisões Técnicas

### 1. Representação em Bitboard (`crates/core`)
- O tabuleiro padrão (10×20 visíveis + buffer superior) usa `[u16; 24]`, onde os 10 bits menos significativos representam as colunas de cada linha.
- Operações de colisão, line clear, cálculo de altura de coluna, buracos e transições rodam em operações bitwise diretas — essencial para o solver avaliar milhares de estados em poucos milissegundos.

### 2. Regras & Handling (Padrão TETR.IO / Jstris)
- **SRS+:** tabelas de wall kick para `CW`, `CCW` e rotação `180°`.
- **T-Spin detection:** regra dos 3 cantos + distinção de T-Spin Mini vs Full (incluindo kick 5).
- **Handling:** `DAS`, `ARR` (incluindo `0ms` instantâneo) e `SDF` (incluindo `∞` instant soft drop).
- **Gravidade:** desligada por padrão no modo treino (com toggle opcional).
- **Controles:** remapeamento completo + atalhos de 1 tecla para **Undo** e **Reset**.

### 3. Renderização & UX Visual
- **Canvas 2D puro** dirigido por `requestAnimationFrame`.
- **Visual minimalista:**
  - Ghost padrão de queda (translúcido/sutil) para referência de posição atual.
  - **Target ghost** da estratégia em destaque visual claro.
  - Alerta objetivo de **`HOLD`** quando trocar de peça for a jogada ótima.
- **HUD enxuto:** taxa de acerto (`%`), streak, PPS, fase/variação atual (ex.: `TKI-3 Castle → T-Spin`) e histórico simples por estratégia salvo em `localStorage`.

### 4. Performance & Deploy na VPS
- Solver de mid-game roda em **Web Worker** dedicado (compilado no mesmo WASM ou entry point separado) para nunca bloquear o loop de 60–144fps nem o input de DAS/ARR.
- Build de produção com `opt-level = "z"` (ou `"s"`), `lto = true`, `codegen-units = 1` e `wasm-opt -Oz`.
- Deploy estático: basta servir `dist/` via Nginx/Caddy com compressão Brotli/Gzip e cache imutável para `.wasm`.

Ver também: [Estratégias & Solver](./strategies.md) | [Roadmap](./roadmap.md)
