# Plano de Implementação — Fase 2 (Openers: TKI-3, MKO, PCO)

Este documento é um guia autocontido para implementar a **Fase 2** do `tetra-learn` em Rust/WASM.
Leia `docs/architecture.md` e `crates/core/src/{piece,board,srs,bag,game}.rs` antes de editar.

---

## 0. Regras do Projeto & Convenções Críticas
- **Zero dependências externas** em `crates/core` (manter `Cargo.toml` limpo).
- **Sistema de coordenadas de `crates/core`:**
  - `x`: `0..10` (esquerda → direita).
  - `y`: `0..24` (**de baixo para cima**: `y = 0` é a linha do chão, `y = 19` é o topo visível, `y = 20` é spawn).
  - Todas as células de peça são dadas por `Piece::cells(rot)` relativas ao pivô `(x, y)`.
- **Build & Validação obrigatória ao final:**
  1. `cargo test -p tetra-core` (todos os testes passando, 0 warnings).
  2. `wasm-pack build crates/web --target web --out-dir ../../web/pkg --release` (0 erros).

---

## 1. Helper de Espelhamento em `crates/core/src/piece.rs`

Adicionar método `Placement::mirror(self) -> Placement` com a fórmula exata para o sistema de pivôs já existente em `piece.rs`:
- Para `Piece::I` e `Piece::O`: `x' = 8 - self.x`
- Para `Piece::T, S, Z, J, L`: `x' = 9 - self.x`
- `piece' = self.piece.mirror()`
- `rot' = self.rot.mirror()`
- `y' = self.y`

Adicionar também `Placement::cells(self) -> [(i8, i8); 4]` retornando `(self.x + dx, self.y + dy)` para cada `(dx, dy)` em `self.piece.cells(self.rot)`.

**Teste unitário obrigatório:** para todas as 7 peças × 4 rotações em uma posição válida `(4, 5)`, verificar que o conjunto de células de `p.mirror()` é exatamente `{(9 - cx, cy) | (cx, cy) ∈ p.cells()}`.

---

## 2. Engine de Openers em `crates/core/src/openers/`

Criar o módulo `crates/core/src/openers/mod.rs` e exportar em `crates/core/src/lib.rs`.

### 2.1 Tipos Públicos
```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum OpenerId {
    None,
    Tki3,
    Mko,
    Pco,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BagMode {
    ValidForOpener,
    Random,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OpenerHint {
    pub target: Placement,
    pub should_hold: bool,
    pub label: &'static str, // ex: "TKI-3 (Flat Top)", "MKO", "PCO"
}
```

### 2.2 Modelo Declarativo de Opener (`OpenerPattern`)
Cada variação de opener (ex.: `TKI-3 Flat Top`, `TKI-3 Castle Top`, `TKI-3 Fonzie Top`, `MKO`, `PCO`) é definida como um conjunto de 7 `OpenerSlot`s para a 1ª bag:
```rust
pub struct OpenerSlot {
    pub placement: Placement,
    /// Máscara de bits (índices 0..7) dos slots que DEVEM estar colocados antes deste
    /// para evitar peças flutuando (dependências de suporte/overhang).
    pub requires_mask: u8,
    /// Se true, a peça é a peça final (ex: o T do TSD ou a última peça do PCO).
    pub is_finisher: bool,
}

pub struct OpenerVariation {
    pub id: OpenerId,
    pub name: &'static str,
    pub slots: [OpenerSlot; 7],
}
```

### 2.3 Lógica do `OpenerTracker`
Manter um `OpenerTracker` leve no `GameState` (e incluir no `GameSnapshot` para funcionar com **Undo**!):
- Guarda `opener: OpenerId`, `variation_index: Option<usize>`, `mirrored: bool`, `placed_mask: u8`, `active: bool` (vira `false` se o jogador desviar do plano ou completar os 7 slots).
- **Seleção automática de variação + espelhamento no início da bag:**
  - Ao iniciar/resetar com a 1ª bag (7 peças conhecidas), testar todas as variações do `OpenerId` escolhido nas 2 orientações (`mirrored = false` e `mirrored = true`).
  - Simular com um pequeno resolvedor guloso/backtracking sobre a ordem da bag (permitindo `Hold`): escolher a primeira `(variation, mirrored)` que consegue colocar todos os 7 slots respeitando `requires_mask`.
  - Se nenhuma variação encaixar (possível no modo `BagMode::Random`), marcar `active = false`.
- **Cálculo de `current_hint(active: Piece, hold: Option<Piece>, next: Option<Piece>, can_hold: bool) -> Option<OpenerHint>`:**
  1. Se `!self.active`, retorna `None`.
  2. Verifica se existe um slot não colocado (`(placed_mask & (1 << i)) == 0`) cujo `requires_mask` já foi satisfeito (`(placed_mask & slot.requires_mask) == slot.requires_mask`) e cuja peça (já considerando `mirrored`) é igual a `active`:
     - Se sim → retorna `Some(OpenerHint { target, should_hold: false, label })`.
  3. Se não, e `can_hold == true`:
     - Determina qual peça entraria em jogo ao apertar Hold (`hold.unwrap_or(next)`).
     - Se essa peça satisfaz algum slot disponível → retorna `Some(OpenerHint { target: target_da_peca_trocada, should_hold: true, label })`.
     - Mesmo se a peça atual precisar ser guardada no Hold para liberar a fila (ex.: segurar `T` ou `O` para o final), checar se dar Hold mantém a bag solucionável e sinalizar `should_hold: true`.
  4. Caso contrário → `None`.
- **Atualização ao dar `hard_drop()` (`on_piece_locked(placed: Placement)`):**
  - Se o `Placement` colocado corresponde às mesmas 4 células (ordem independente, para aceitar rotações equivalentes de `I`/`O`/`S`/`Z`) de algum slot disponível:
    - Marca o bit em `placed_mask`.
    - Retorna `Hit` (acerto).
    - Se `placed_mask == 0b111_1111`, marca opener concluído (`completed = true`, `active = false`).
  - Se o jogador colocou em outra posição:
    - Marca `active = false` (desviou do opener) e retorna `Miss`.

---

## 3. Definições dos 3 Openers (com Critérios Matemáticos)

Implementar em arquivos separados dentro de `crates/core/src/openers/`:
- `crates/core/src/openers/tki3.rs` — **TKI-3** (pelo menos **Flat Top**, **Castle Top** e **Fonzie Top**).
- `crates/core/src/openers/mko.rs` — **MKO Stacking** (Bag 1 com TSD no lado esquerdo/espelhado e base 4-high limpa à direita).
- `crates/core/src/openers/pco.rs` — **PCO** (Bag 1 formando a caixa exata de 6 colunas × 4 linhas = 24 células nas colunas `0..6` com poço limpo de 4×4 nas colunas `6..10`, e `T` colocado ou guardado conforme a variação padrão).

> **Atenção:** Todas as coordenadas devem ser validadas automaticamente pelos testes da Seção 5 (sem sobreposição, sem células fora do board, sem peças flutuando e com detecção real de T-Spin / caixa 6×4).

---

## 4. Gerador de 7-Bag Filtrado (`crates/core/src/bag.rs` + `game.rs`)

Adicionar suporte a `BagMode`:
- `BagMode::Random`: comportamento atual (7-bag padrão).
- `BagMode::ValidForOpener`: para a **1ª bag** após `new()`/`reset()`, gerar permutações de 7-bag até encontrar uma que seja solucionável por pelo menos uma variação do `OpenerId` selecionado (com ou sem espelhamento). A partir da 2ª bag em diante, segue 7-bag normal.
- Adicionar em `GameState`:
  - `pub opener_id: OpenerId`
  - `pub bag_mode: BagMode`
  - `pub opener_hits: u32` e `pub opener_attempts: u32` (para taxa de acerto `%`)
  - `pub fn set_strategy(&mut self, opener: OpenerId, bag_mode: BagMode, seed: u64)`
  - `pub fn current_hint(&self) -> Option<OpenerHint>`
  - `pub fn phase_label(&self) -> &'static str` (ex.: `"TKI-3 (Castle Top)"`, `"Opener Complete"`, `"Free Play"`)

---

## 5. Testes Unitários Obrigatórios (`crates/core/tests/opener_tests.rs`)

Escrever testes que garantam 100% de corretude geométrica (o build só está pronto quando todos passarem):
1. **`mirror_exact_cells`:** testa `Placement::mirror()` para todas as 7 peças × 4 rotações.
2. **`all_openers_geometry_valid`:** para cada variação de `TKI-3`, `MKO` e `PCO` (normal e espelhada):
   - Nenhuma célula fora de `0..10` × `0..24`.
   - Zero sobreposição entre os 7 slots (exceto se o finisher limpar linhas após os 6 primeiros).
   - Ao simular os 6 primeiros slots em ordem topológica de `requires_mask`, nenhuma peça flutua (ou seja, `board.collides(p, rot, x, y - 1) == true` no momento de travar — está apoiada no chão ou em outra peça).
3. **`tki3_and_mko_produce_real_tsd`:** simular os 6 primeiros slots + travar o `T` no slot finisher com `last_was_rotation = true` e verificar:
   - `board.detect_t_spin(...) == TSpinKind::Full`
   - `board.lock_piece(...) == 2` (T-Spin Double real!).
4. **`pco_fills_exact_6x4_box`:** simular os 6 slots da caixa do PCO (excluindo o `T` se for variação de 6 peças + T, ou todas as 7 peças se preencher 28 células — preferir a variação canônica de 6 peças preenchendo exatamente `rows 0..4`, `cols 0..6`, mask `0b00_0011_1111` em cada linha `0..4`, deixando `cols 6..10` 100% vazias; ou incluir o `T` na caixa conforme padrão escolhido e testar a máscara exata).
5. **`valid_bag_generator_100_runs`:** para cada `OpenerId` (`Tki3`, `Mko`, `Pco`), rodar 100 seeds diferentes em `BagMode::ValidForOpener` e verificar que em 100% dos casos o bot de teste seguindo `game.current_hint()` (executando `hold()` quando `should_hold == true` e colocando no `target`) completa o opener sem erros.
6. **`undo_restores_opener_tracker`:** colocar 2 peças, errar a 3ª (desativando o opener), chamar `game.undo()` e verificar que `game.current_hint()` volta a ser `Some(...)`.

---

## 6. Integração Web (`crates/web` + `web/`)

1. **`web/index.html`:** adicionar card **"Estratégia"** na sidebar (acima de Handling) com:
   - `<select id="strategy-select">`: `Livre (Sem Opener)`, `TKI-3`, `MKO`, `PCO`.
   - `<select id="bag-mode-select">`: `Bag Válida`, `7-Bag Aleatório`.
2. **`crates/web/src/config.rs`:** persistir `opener_id` e `bag_mode` no `localStorage`.
3. **`crates/web/src/lib.rs`:**
   - Ligar listeners de `change` nos selects → chama `game.set_strategy(...)` e salva config.
   - Passar `game.current_hint().map(|h| (h.target, h.should_hold))` para `renderer::render(...)`.
4. **`crates/web/src/renderer.rs`:**
   - Exibir o `phase_label` no topo do canvas ou painel esquerdo.
   - Exibir taxa de acerto (`ACC: XX%`) no painel esquerdo quando `opener_attempts > 0`.
   - Destacar o box de `HOLD` com borda âmbar (`#f59e0b`) + texto `PRESS HOLD!` quando `should_hold == true`.

---

## 7. Checklist Final de Entrega
- [ ] `cargo test -p tetra-core` passando 100%
- [ ] `wasm-pack build crates/web --target web --out-dir ../../web/pkg --release` sem erros
- [ ] Atualizar checklist da Fase 2 em `docs/roadmap.md`
- [ ] Commitar e dar `git push` na branch de trabalho (ou `main`)
