# Estratégias & Solver

O motor de recomendação (target ghost) é **híbrido**: combina regras determinísticas para openers com busca heurística em bitboard para mid-game.

---

## 1. Openers Determinísticos (v1)
Os openers cobrem as primeiras bags (1ª e 2ª bag) com precisão exata e custo `< 1ms`.

### Pacote v1
- **TKI-3** (variações *Flat Top*, *Castle Top*, *Fonzie Top*)
- **MKO Stacking**
- **PCO** (*Perfect Clear Opener*)

### Comportamento
- **Espelhamento automático:** cada opener suporta orientação normal e espelhada, escolhendo automaticamente a orientação compatível com a ordem da bag.
- **Consciência de Hold:** se a peça atual não encaixa mas a peça em `Hold` (ou a próxima via `Hold`) encaixa, o motor dispara o alerta de **`HOLD`**.
- **Modos de Geração de Bag:**
  - **Bag Válida (padrão para drills):** gera 7-bags reais filtradas para garantir que o opener selecionado seja executável.
  - **7-Bag 100% Aleatório (toggle):** se a bag não comportar o opener, o motor faz fallback imediato para o solver de mid-game.
- **Transição automática:** ao concluir as bags do opener, a partida continua normalmente usando o perfil de mid-game selecionado, atualizando o indicador na HUD (ex.: `TKI-3 Castle → T-Spin`).

---

## 2. Solver de Mid-game (v1)
Roda no **Web Worker (WASM)** usando a fila `Next 5` + `Hold`.

### Pacote v1
- **T-Spin / Freestyle:** prioriza criação e execução de T-Spins (cavidades, overhangs, B2B e combos).
- **LST (7-3 Stacking):** incentiva poço nas colunas 8–10, manutenção de paridade e superfície limpa para loop de L/S/T.
- **Downstack:** minimiza buracos, células acima de buracos, transições de linha/coluna e altura máxima.

### Pipeline de Busca
1. **Move Generator com Reachability (BFS/DFS em estados `(x, y, rot)`):**
   - Não se limita a hard drops retos; explora movimentos laterais, soft drops e rotações SRS+ (incluindo tucks e spins por baixo de overhangs).
2. **Beam Search (profundidade 3–5 peças):**
   - Considera jogar a peça atual ou usar `Hold`.
   - Avalia estados finais com a função heurística específica do perfil ativo.
   - Retorna a melhor jogada `(target_placement, should_hold)` para renderizar o target ghost.

---

## 3. Modos de Treino
- **Guiado (padrão):** target ghost sempre visível + alerta de `HOLD`.
- **Dica ao errar:** ghost oculto; aparece apenas quando o jogador foge do plano.
- **Prova:** sem ghost, mede precisão (`%`) e streak puros.
- **Modo Estrito (toggle opcional):** reverte a peça automaticamente caso não seja colocada na posição alvo.

Ver também: [Arquitetura](./architecture.md) | [Roadmap](./roadmap.md)
