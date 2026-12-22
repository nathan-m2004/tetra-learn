# Plano de Implementação — Fase 4 (Modos de Treino, Keybinds, Stats Locais & Deploy VPS)

Este documento é um guia autocontido para implementar a **Fase 4** (polimento final e deploy) do `tetra-learn` em Rust/WASM.
Leia `docs/architecture.md`, `crates/web/src/{lib,config,input,renderer}.rs` e `web/index.html` antes de editar.

---

## 0. Regras do Projeto & Convenções Críticas
- **Zero dependências externas** em `crates/core` e **sem `serde`/`serde_json`** em `crates/web` (usar formato simples `chave=valor\n` no `localStorage`).
- **Zero warnings no Clippy:** o projeto precisa passar em `cargo clippy --workspace --all-targets -- -D warnings`.
- **Build & Validação obrigatória ao final:**
  1. `cargo clippy --workspace --all-targets -- -D warnings`
  2. `cargo test -p tetra-core`
  3. `./scripts/build-dist.sh` (gera `dist/` pronto para deploy estático na VPS)

---

## 1. Modos de Treino & Modo Estrito (`crates/web/src/config.rs`, `lib.rs`, `renderer.rs`)

### 1.1 Novos Campos em `AppConfig` (`config.rs`)
```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrainingMode {
    Guided,       // Ghost alvo sempre visível (padrão)
    HintOnError,  // Ghost oculto até errar uma peça (reaparece até acertar novamente)
    Test,         // Ghost e alerta HOLD sempre ocultos (mede memória muscular pura)
}
```
- Adicionar `pub training_mode: TrainingMode` (padrão `Guided`) e `pub strict_mode: bool` (padrão `false`) em `AppConfig` e persistir ambos em `localStorage` (`training_mode=guided|hint_on_error|test`, `strict_mode=0|1`).

### 1.2 Avaliação de Acerto/Erro, Streak & Flash Visual (`lib.rs` + `renderer.rs`)
Unificar a checagem de acerto/erro ao dar `hard_drop` (cobrindo tanto **Opener** quanto **Mid-game** quando houver target ativo):
- Antes de executar `game.hard_drop()`:
  - Capturar o hint ativo atual `active_target: Option<(Placement, bool)>` (do opener ou do `midgame_hint`).
  - Calcular `drop_y = game.ghost_y()` e `intended = Placement::new(game.active.piece, game.active.rot, game.active.x, drop_y)`.
  - Se houver `Some((target, should_hold))`:
    - `is_hit = !should_hold && target.piece == intended.piece && target.same_cells(intended)`.
    - **Se `!is_hit && config.strict_mode`:**
      - **NÃO** chamar `game.hard_drop()`!
      - Disparar feedback visual vermelho (`flash_kind = FlashKind::Miss`, `flash_until_ms = now + 220.0`).
      - Zerar `streak = 0`, registrar miss nas estatísticas locais e ativar `reveal_hint_after_error = true` (para o modo `HintOnError`).
      - Retornar mantendo a peça atual viva para o jogador corrigir.
    - **Caso contrário (modo normal):**
      - Executar `game.hard_drop()`.
      - Se `is_hit`: incrementar `streak`, atualizar `best_streak`, registrar `hit` nas stats locais, `reveal_hint_after_error = false`, disparar feedback verde sutil (`flash_until_ms = now + 120.0`). Se o opener acabou de completar (`completed` mudou de `false` para `true`), registrar `completion` nas stats locais!
      - Se `!is_hit`: zerar `streak`, registrar `miss` nas stats locais, `reveal_hint_after_error = true`, disparar feedback vermelho sutil (`flash_until_ms = now + 220.0`).

### 1.3 Regra de Visibilidade do Ghost (`lib.rs`)
Ao passar `visible_hint` para `renderer::render(...)`:
- `TrainingMode::Guided` → `active_target`
- `TrainingMode::HintOnError` → se `reveal_hint_after_error` então `active_target` senão `None`
- `TrainingMode::Test` → `None`

### 1.4 Feedback Visual & Streak na HUD (`renderer.rs`)
- Mostrar `STREAK` no painel esquerdo (quando `streak > 0` ou sempre junto das métricas).
- Quando `now_ms < flash_until_ms`: desenhar a borda do tabuleiro em `#4ade80` (acerto) ou `#f87171` (erro / bloqueio estrito) em vez do `#334155` padrão.

---

## 2. Histórico Local por Estratégia (`crates/web/src/stats.rs`)

Criar `crates/web/src/stats.rs` com persistência em `localStorage` (`STORAGE_KEY = "tetra_learn_stats_v1"`):
```rust
#[derive(Debug, Clone, Copy, Default)]
pub struct StrategyStat {
    pub hits: u32,
    pub attempts: u32,
    pub best_streak: u32,
    pub completions: u32, // openers concluídos (para TKI-3, MKO, PCO)
}
```
- Guardar um array/mapa fixo para as 6 chaves: `"tki3"`, `"mko"`, `"pco"`, `"tspin"`, `"lst"`, `"downstack"` (sem `HashMap` complexo ou usando `[( &'static str, StrategyStat ); 6]`).
- Formato em `localStorage`: uma linha por estratégia `key=hits,attempts,best_streak,completions`.
- Métodos:
  - `StatsStore::load()`, `StatsStore::save()`
  - `record_hit(&mut self, key: &str, current_streak: u32)`
  - `record_miss(&mut self, key: &str)`
  - `record_completion(&mut self, key: &str)`
  - `reset_all(&mut self)`
- Na sidebar (`web/index.html`), adicionar um card enxuto **"Progresso (Local)"** exibindo para a estratégia ativa (opener se selecionado, senão mid-game):
  - Acerto total (`XX%` e `hits/attempts`)
  - Melhor Streak
  - Completions (quando for opener)
  - Botão `"Zerar Stats"`

---

## 3. Remapeamento Interativo de Teclas (`web/index.html` + `crates/web/src/lib.rs`)

Substituir a lista estática de controles na sidebar por botões clicáveis de remapeamento (1 botão por ação: `left`, `right`, `soft_drop`, `hard_drop`, `rot_cw`, `rot_ccw`, `rot_180`, `hold`, `undo`, `reset`) + botão `"Padrão"`:
- Adicionar em `App`: `listening_bind: Option<BindAction>` (enum das 10 ações).
- Ao clicar no botão de uma ação:
  - Define `listening_bind = Some(action)` e muda o texto do botão para `"..."` (com classe CSS `.listening`).
  - No handler global de `keydown`: **se `listening_bind` for `Some(action)`**, consumir o evento (`e.prevent_default()`):
    - Se `e.code() == "Escape"` → cancelar remapeamento sem alterar.
    - Caso contrário → atualizar `config.binds` com `e.code()`, salvar no `localStorage`, limpar `listening_bind = None` e atualizar os labels dos botões.
  - Helper `pretty_key(code: &str) -> String` para exibir nomes curtos nos botões (`"ArrowLeft"` → `"←"`, `"Space"` → `"Space"`, `"KeyZ"` → `"Z"`, `"Backspace"` → `"Bksp"`, etc.).
- Botão `"Padrão"` restaura `KeyBinds::default()`, salva no `localStorage` e atualiza os labels.

---

## 4. UI da Sidebar (`web/index.html` + `web/style.css`)

No card **"Estratégia"**, adicionar abaixo de `Mid-game`:
- `<select id="training-mode-select">`:
  - `guided` → `Guiado (Ghost)` (selected)
  - `hint_on_error` → `Dica ao errar`
  - `test` → `Prova (Sem Ghost)`
- `<label class="toggle"><input id="strict-toggle" type="checkbox" /> <span>Modo Estrito</span></label>`
- Garantir `blur()` nos `<select>` e `<button>` ao interagir para que `Space`/setas voltem imediatamente pro jogo.

---

## 5. Build de Produção & Deploy Estático na VPS

### 5.1 Script `scripts/build-dist.sh` (executável `chmod +x`)
```bash
#!/usr/bin/env bash
set -euo pipefail

export PATH="$HOME/.cargo/bin:$PATH"

cargo clippy --workspace --all-targets -- -D warnings
cargo test -p tetra-core
wasm-pack build crates/web --target web --out-dir ../../web/pkg --release

rm -rf dist
mkdir -p dist/pkg
cp web/index.html web/style.css web/worker.js dist/
cp web/pkg/tetra_web.js web/pkg/tetra_web_bg.wasm dist/pkg/

echo "=== Build dist/ pronto ==="
ls -lh dist/ dist/pkg/
echo -n "WASM gzipped bytes: "
gzip -c dist/pkg/tetra_web_bg.wasm | wc -c
```

### 5.2 Guia de Deploy (`docs/deploy.md`)
Documentar de forma direta e curta:
- Como rodar `./scripts/build-dist.sh` e copiar `dist/` via `rsync` para a VPS (ex.: `/var/www/tetra-learn`).
- Exemplo pronto de bloco **Nginx** (garantindo `application/wasm`, `gzip on`, cache de 1 ano para `.wasm` e `no-cache` para `index.html`).
- Exemplo pronto de bloco **Caddy** (`file_server`, `encode zstd gzip`, headers de cache).

---

## 6. Checklist Final de Entrega
- [ ] `cargo clippy --workspace --all-targets -- -D warnings` com **0 warnings**
- [ ] `cargo test -p tetra-core` passando 100%
- [ ] `./scripts/build-dist.sh` executando limpo e gerando `dist/` completo
- [ ] Atualizar checklist da Fase 4 em `docs/roadmap.md`
- [ ] Commitar e dar `git push` na branch `feat/phase-4-polish-deploy`
