# Roadmap

## Fase 1 — Core + Jogo Jogável
> **Objetivo:** Tetris fiel ao padrão TETR.IO/Jstris rodando 100% em Rust/WASM no navegador.

- [x] Criar Cargo workspace (`crates/core` e `crates/web`) e shell estático (`web/`)
- [x] Implementar bitboard (`[u16; 24]`), peças, colisão, line clear e detecção de T-Spin
- [x] Implementar SRS+ completo (CW, CCW, 180° + wall kicks) com testes unitários
- [x] Implementar 7-bag, Hold, Next 5, Undo stack e Reset rápido
- [x] Implementar Canvas 2D renderer + loop de input (DAS / ARR / SDF) em `crates/web`
- [x] Persistência de keybinds e handling em `localStorage`

## Fase 2 — Openers (TKI-3, MKO, PCO)
> **Objetivo:** treinar openers com target ghost exato, espelhamento e alerta de `HOLD`.

- [ ] Definir schema/trait declarativo de openers em `crates/core/src/openers/`
- [ ] Implementar **TKI-3** (Flat / Castle / Fonzie), **MKO** e **PCO**
- [ ] Implementar suporte a espelhamento automático e recomendação de `HOLD`
- [ ] Implementar gerador de 7-bag filtrado (bags válidas) + toggle de 7-bag 100% aleatório
- [ ] Renderizar target ghost distinto do drop ghost + indicador visual de `HOLD`

## Fase 3 — Solver Mid-game em Web Worker
> **Objetivo:** sugestões rápidas e precisas de mid-game sem travar os 60–144fps.

- [ ] Implementar move generator com reachability (suporte a tucks e spins)
- [ ] Implementar beam search com avaliação heurística em bitboard
- [ ] Criar perfis heurísticos: **T-Spin/Freestyle**, **LST 7-3** e **Downstack**
- [ ] Conectar solver ao Web Worker WASM + transição automática Opener → Mid-game

## Fase 4 — Modos de Treino, Métricas & Deploy
> **Objetivo:** polir experiência de estudo e publicar build estático otimizado na VPS.

- [ ] Implementar modos de treino: Guiado, Dica ao errar, Prova e toggle de Modo Estrito
- [ ] Adicionar HUD enxuto (acerto %, streak, PPS, fase atual) + histórico local por estratégia
- [ ] Tela/modal de configuração de keybinds e handling (DAS/ARR/SDF)
- [ ] Pipeline de build otimizado (`lto = true`, `wasm-opt -Oz`) e instruções de deploy estático (Nginx/Caddy)

Ver também: [Arquitetura](./architecture.md) | [Estratégias & Solver](./strategies.md)
