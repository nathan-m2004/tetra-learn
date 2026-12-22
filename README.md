# tetra-learn

Treinador de estratégias de Tetris ultra-otimizado, **100% em Rust compilado para WebAssembly (WASM)**, feito para rodar estaticamente em VPS com custo zero de backend.

Escolha um opener (como **TKI-3**, **MKO** ou **PCO**) ou um estilo de mid-game (**T-Spin/Freestyle**, **LST 7-3**, **Downstack**) e jogue vendo um **ghost da melhor jogada** + alerta de **HOLD**, treinando memória muscular sem precisar pausar para pensar.

## Stack & Princípios
- **100% client-side (estático):** zero servidor de jogo/solver na VPS.
- **100% Rust (`wasm-bindgen` + `web-sys` + Canvas 2D):** sem framework JS pesado, binário WASM enxuto (`lto = true`, `wasm-opt -Oz`), renderização direta a 60–144fps.
- **Solver em Web Worker:** busca em bitboards rodando fora da thread de renderização para manter latência de input mínima.
- **Handling padrão TETR.IO / Jstris:** SRS+ (com rotação 180°), Hold, Next 5, DAS/ARR/SDF (`∞`) configuráveis e persistidos em `localStorage`.

## Documentação
Esta pasta `docs/` também pode ser aberta diretamente como um vault no **Obsidian**:
- [Arquitetura](./docs/architecture.md) — layout do workspace Rust, bitboards, SRS+, Web Worker e deploy estático.
- [Estratégias & Solver](./docs/strategies.md) — openers determinísticos, geração de bags, espelhamento e beam search de mid-game.
- [Roadmap](./docs/roadmap.md) — fases de implementação e critérios de conclusão.
