# S1 · SHOW · LIVE (pools, grade de cenas, bancadas, status)

Type: implement
Status: ready-for-agent
Blocked by: 01, 02

## Escopo

A tela viva da referência: shell (01) + pools + grade `PLAYBACK · PÁGINA 1` + `BANCADAS · FADERS` + barra de status. Pools de cores/posições entram com estado vazio honesto até a issue 04.

## Notes

- **Grade (células = funções)**: `state.functions` em ordem do `.qxw`; grade de 11 colunas (célula 132×80, pitch ~139,6×190), 3 linhas visíveis (33 slots). Numeração sequencial `01..` (slots estáveis = issue 12). Cor por kind: `Scene` verde, `RGBMatrix` vermelho, outras âmbar. Estados: parada = contorno + fundo translúcido 10%; rodando (`state.running`) = fundo 20% + contorno forte; vazia = tracejada `#333842` com `+` no hover → `scene.create {name}` + `query.functions`. Click = `function.set_status running/stopped` (toggle). Tempo da célula = `fade_in` da cena via `query.scene` (buscar por célula visível, cacheado; RGBMatrix: sem tempo). Meta `N/48 CENAS` (N = funções de cena/efeito listadas; 48 constante do design).
- **STORE v1**: com STORE armado (dock), click em célula vazia → `dmxdump.to_scene { name: prompt("nome da cena"), nonzero_only: true }` + `query.functions`; célula ocupada = issue 13. Em EDIT sem STORE armado, célula vazia = `scene.create`.
- **Pools** (`console/pools/`): GRUPOS = `groups.list` (botões 124×32, 2 colunas; click alterna seleção visual — vira `programmer.select` na 05); CORES = `palettes.list` filtrado `type == Color` depois da 04, hoje estado vazio `sem paletas no show`; POSIÇÕES & EFEITOS = idem (Pan/Tilt/PanTilt/Shutter/Gobo/Zoom). Metas `N` por seção; rótulos uppercase 10px/ls 10%.
- **Bancadas** (`console/bank/`): uma coluna 181px por widget `kind == "slider"` (compatível com `Legacy.qxw`), na ordem do widget id; nome = caption, valor = `state.sliders[id]` (`NN%`), trilho 6px + level verde + thumb 26×16, drag → `widget.set_value`. Botão por `slider_mode`: `Submaster` → `FLASH`, `Playback` → `GO`, `Level` → `TOGGLE`; v1: FLASH = `set_value 255` no press e valor anterior no release, GO = `set_value 255`, TOGGLE = alterna 0↔255 (aproximação; semântica real = issue 15). Meta `N BANCADAS`.
- **Status bar**: `NENHUM APARELHO SELECIONADO` / `N SELECIONADOS` (seleção = UI até 05) e `SAÍDA CONGELADA` quando blind (issue 06/07).
- Layout reflui: no LIVE o drawer está colapsado (24px). Sem paging real (issue 12).

## Critérios

- Smoke tests com estado fake: célula por kind/estado, click emite `function.set_status`, `+` cria cena, STORE armado cria cena via dump, bancada emite `widget.set_value`, meta de cenas correta.
- Comparação visual com o quadro 01 da referência (grid/pools/bancadas/status).
