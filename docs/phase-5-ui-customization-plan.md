# Plano de Implementação — Fase 5 (v1.1: UI Limpa, Troca de Ghost, Customização Total & Áudio)

Este documento é um guia autocontido para implementar a atualização **v1.1** do `tetra-learn` em Rust/WASM.
Leia `docs/architecture.md`, `crates/web/src/{lib,config,renderer,stats}.rs` e `web/{index.html,style.css}` antes de editar.

---

## 0. Regras do Projeto & Convenções Críticas
- **Zero dependências externas** em `crates/core` e **sem `serde`/`serde_json`** em `crates/web`.
- **Zero assets de áudio externos:** SFX 100% sintéticos via Web Audio API (`web-sys`).
- **Zero warnings no Clippy:** `cargo clippy --workspace --all-targets -- -D warnings` obrigatório.
- **Validação final:** `./scripts/build-dist.sh` rodando limpo e gerando `dist/` completo.

---

## 1. Tela Limpa de Gameplay + Modal de Menu com Abas (`web/index.html`, `web/style.css`, `crates/web/src/lib.rs`)

### 1.1 Gameplay 100% Limpo
- Remover a sidebar permanente da tela de gameplay.
- Na tela principal, exibir **apenas**:
  - O `<canvas id="game-canvas">` centralizado na tela (escalado via CSS `transform: scale(var(--board-scale))` ou dimensões proporcionais ao `board_scale`).
  - Um **pill/botão discreto no canto superior direito** (ex.: `⚙ Menu [Esc]`) que não compete com o tabuleiro.
- Atalhos rápidos na gameplay permanecem intactos (`R` Reset, `Backspace` Undo, etc.).

### 1.2 Modal Overlay de Menu (`Esc` ou botão `⚙ Menu`)
- Overlay centralizado com fundo escurecido (`backdrop-filter: blur(6px)`), clicável fora para fechar.
- **Enquanto o modal estiver aberto:**
  - Pausar input de gameplay (`keydown`/`keyup` do jogo) e gravidade.
  - Soltar teclas seguradas (`input.clear_held()`) ao abrir o menu para evitar peças correndo sozinhas ao fechar.
- **Regra do `Esc`:**
  - Se `listening_bind.is_some()` (gravando uma tecla na aba Controles) → `Esc` cancela a gravação e mantém o menu aberto.
  - Caso contrário → `Esc` abre/fecha o menu.
- **5 Abas dentro do Modal:**
  1. **Estratégia:** Opener (`Livre`, `TKI-3`, `MKO`, `PCO`), 7-Bag (`Bag Válida`, `100% Aleatório`), Mid-game (`T-Spin`, `LST 7-3`, `Downstack`, `Desligado`), Modo de Treino (`Guiado`, `Dica ao errar`, `Prova`), toggle `Modo Estrito`, botões `Undo` e `Reset`.
  2. **Handling:**
     - **Presets em 1 clique:**
       - `TETR.IO Padrão` (`DAS 133`, `ARR 10`, `SDF 0`)
       - `Jstris Rápido` (`DAS 115`, `ARR 0`, `SDF 0`)
       - `0 ARR Instantâneo` (`DAS 100`, `ARR 0`, `SDF 0`)
     - Inputs numéricos de `DAS`, `ARR`, `SDF` + toggle `Gravidade ligada`.
  3. **Controles:** remapeamento interativo das 10 ações + botão `Restaurar Padrão`.
  4. **Aparência & Áudio:**
     - **Tema de cor:** `Midnight` (padrão), `OLED Black`, `Nord`, `Dracula`, `Light`.
     - **Skin dos blocos:** `Bevel` (padrão), `Flat`, `Neon`, `Glossy`.
     - **Paleta das peças:** `Guideline` (TETR.IO), `Pastel`, `Alto Contraste` (daltônico-friendly), `Monocromático`.
     - **Controles finos (sliders):**
       - Opacidade do Grid (`0%` – `100%`, padrão `35%`)
       - Opacidade do Target Ghost (`10%` – `80%`, padrão `24%`)
       - Zoom do Tabuleiro (`75%` – `150%`, padrão `100%`)
       - Peças no Next (`1` – `5`, padrão `5`)
       - Toggle **Modo Zen** (oculta estatísticas/métricas da HUD lateral no Canvas, mantendo só Hold, Board e Next)
     - **Áudio (SFX):** toggle `Efeitos Sonoros` + slider de `Volume` (`0%` – `100%`, padrão `45%`).
     - **Exportar / Importar Config:** campo de texto + botões `Copiar Config` e `Aplicar Config` (usa o próprio formato `chave=valor` serializado em uma linha separado por `;`).
  5. **Progresso:** resumo das stats locais (`hits/attempts`, `%`, `best_streak`, `completions`) de todas as estratégias + botão `Zerar Stats`.

---

## 2. Troca de Visual: Peça Controlada (Borda Branca) vs Target Ghost (Apagado)

Em `crates/web/src/renderer.rs`, inverter claramente a hierarquia visual:
1. **Target Ghost da Estratégia (`draw_target_cell`):**
   - **Mais apagado/translúcido**, sem borda branca.
   - Preenchimento na cor da peça com `alpha = config.target_ghost_opacity` (padrão `0.24`) + contorno suave na mesma cor da peça (`alpha = target_ghost_opacity * 1.4`, `line_width = 1.0`).
2. **Drop Preview da Peça que Você Segura (`draw_ghost_cell`):**
   - **Borda branca destacada:** preenchimento leve na cor da peça (`alpha = 0.20`) + borda branca nítida (`#ffffff`, `alpha = 0.92`, `line_width = 2.0`).
3. **Peça Ativa lá em cima (`draw_cell` + borda branca leve):**
   - Preenchimento sólido (`alpha = 1.0`) com a `BlockSkin` selecionada + borda branca leve (`rgba(255, 255, 255, 0.55)`, `line_width = 1.5`) destacando que é a peça controlada.
4. **Ordem de desenho no Canvas:**
   - Blocos travados → Target Ghost (apagado) → Drop Preview da sua peça (borda branca) → Peça Ativa (sólida + borda branca leve).

---

## 3. Sistema de Temas, Skins e Paletas (`crates/web/src/theme.rs`)

Criar `crates/web/src/theme.rs` com definições puras em Rust (zero deps):
- `ColorTheme` (`Midnight`, `Oled`, `Nord`, `Dracula`, `Light`):
  - Struct `ThemeColors { page_bg, canvas_bg, board_bg, panel_bg, grid, border, text, muted, accent }`.
  - Função `apply_theme_to_dom(doc, theme)` que seta CSS variables no `document.documentElement` (`--bg`, `--surface`, `--border`, `--text`, `--muted`, `--accent`) para o modal e o fundo da página acompanharem o tema do Canvas instantaneamente!
- `BlockSkin` (`Bevel`, `Flat`, `Neon`, `Glossy`):
  - `Flat`: retângulo limpo sem brilho.
  - `Bevel`: destaque superior + sombra inferior sutil.
  - `Neon`: fundo escuro translúcido da cor + borda brilhante 2px na cor da peça.
  - `Glossy`: preenchimento + brilho diagonal/superior mais marcado.
- `PiecePalette` (`Guideline`, `Pastel`, `HighContrast`, `Mono`):
  - `palette.color_for(piece: Piece) -> &'static str` (usada no lugar de `piece.color_hex()` no renderer!).

---

## 4. Persistência + Export/Import em `crates/web/src/config.rs`

- Estender `AppConfig` com:
  - `theme: ColorTheme`, `skin: BlockSkin`, `palette: PiecePalette`
  - `grid_opacity: f64` (`0.0..=1.0`, padrão `0.35`)
  - `target_ghost_opacity: f64` (`0.10..=0.80`, padrão `0.24`)
  - `board_scale: f64` (`0.75..=1.50`, padrão `1.0`)
  - `next_count: usize` (`1..=5`, padrão `5`)
  - `zen_mode: bool` (padrão `false`)
  - `sfx_enabled: bool` (padrão `true`), `sfx_volume: f64` (`0.0..=1.0`, padrão `0.45`)
- Reutilizar um único par `AppConfig::serialize_with_sep(&self, sep: char) -> String` e `AppConfig::parse_from(raw: &str) -> Self` (aceitando tanto `\n` quanto `;` como separador!).
  - `localStorage` usa `\n`; Export/Import na UI usa `;` (string compacta de 1 linha fácil de copiar/colar!).

---

## 5. Áudio Sintético via Web Audio API (`crates/web/src/audio.rs`)

Adicionar features em `crates/web/Cargo.toml` no `web-sys`:
`"AudioContext"`, `"OscillatorNode"`, `"OscillatorType"`, `"GainNode"`, `"AudioParam"`, `"AudioDestinationNode"`, `"AudioNode"`.

Criar `crates/web/src/audio.rs`:
```rust
#[derive(Debug, Clone, Copy)]
pub enum Sfx {
    Move,
    Rotate,
    Hold,
    HardDrop,
    LineClear,
    TSpin,
    Hit,
    Miss,
    OpenerComplete,
}
```
- `AudioEngine` com `ctx: Option<AudioContext>` inicializado *lazily* no primeiro `play()` (respeita autoplay policy do navegador).
- Cada `Sfx` cria 1 (ou 2) `OscillatorNode` → `GainNode` → `destination` com rampa exponencial curta (`20ms`–`90ms`) escalada por `sfx_volume`.
- Tocar nos eventos correspondentes em `crates/web/src/lib.rs` / `input.rs` (se `sfx_enabled && sfx_volume > 0.0`).

---

## 6. Checklist Final de Entrega
- [ ] Tela de gameplay 100% limpa (só Canvas + pill discreto `⚙ Menu [Esc]`)
- [ ] Modal com 5 abas abrindo/fechando no `Esc` e pausando input da gameplay
- [ ] Drop preview + peça ativa com borda branca; Target Ghost mais apagado (sem borda branca)
- [ ] Temas (5), Skins (4), Paletas (4), sliders de grid/ghost/zoom, Next 1–5, Modo Zen
- [ ] Presets de Handling em 1 clique + Export/Import de configurações
- [ ] SFX sintéticos via Web Audio API com volume e mudo
- [ ] `cargo clippy --workspace --all-targets -- -D warnings` com **0 warnings**
- [ ] `cargo test -p tetra-core` passando 100%
- [ ] `./scripts/build-dist.sh` executando limpo
- [ ] Commitar e dar `git push` na branch `feat/phase-5-ui-customization`
