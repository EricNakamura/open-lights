# S4 · SETUP · TÉCNICO + modais (tabela, lote, saídas, adicionar fixture, assistente)

Type: implement
Status: ready-for-agent
Blocked by: 02, 08

## Escopo

O quadro 05 (tabela densa + ações em lote + alerta) e o quadro 06 (modal SAÍDAS DMX/REDE, popover ADICIONAR FIXTURE e assistente SEU PALCO ESTÁ PRONTO).

## Notes

- **Tabela** (`setup/tech/TechTable.tsx`): colunas `cb | FID | NOME | FIXTURE / MODO | PATCH (UNIV.CH) | CANAIS | INV PAN | INV TILT | SWAP P/T | CURVA DIMMER | AÇÕES`.
  - `FID` = fixture id; `NOME` editável (input → commit `fixture.set_patch { id, name }`); `FIXTURE / MODO` = select de modo da def (`fixture_defs` casando manufacturer/model) → `fixture.set_mode { id, mode }`; `PATCH` = input `u.aaa` (parse; commit → `fixture.set_patch { id, universe, address }`); `CANAIS` = `N ch`; `INV PAN`/`INV TILT`/`SWAP P/T`/`CURVA DIMMER` desabilitados (title TODO issue 16); `AÇÕES` = locate (desabilitado → 16) + excluir (`fixture.delete { id }` + `query.fixtures`).
  - Linhas em conflito: valor de PATCH vermelho (mesmos helpers da 08); seleção por checkbox com contorno âmbar; `esc` limpa a seleção.
- **Barra de lote** (`BulkBar.tsx`, contorno âmbar): `N SELECIONADOS`; `INVERTER PAN`/`INVERTER TILT`/`TROCAR MODO DMX` desabilitados (16); `REENDEREÇAR SEQUENCIAL` = loop `fixture.set_patch` na ordem das linhas selecionadas (primeiro endereço livre antes delas; documentar a regra) + `query.fixtures`; `EXCLUIR` (vermelho) = loop `fixture.delete` + `query.fixtures`; hint `esc para limpar a seleção`.
- **Alerta de conflito**: reusar `ConflictAlert` da 08 (mesmo componente).
- **Modal SAÍDAS** (`setup/modals/OutputsModal.tsx`): por universo (`state.patch`): `PROTOCOLO` select — só `Art-Net` habilitado; `Auto USB-DMX`/`Enttec Open DMX` como exemplos **desabilitados** (issue 18); `DESTINO / INTERFACE` = `output_ip` + `output_uni` + `transmit_mode` (labels à la design: `2.255.255.255 · Sub-Net 0 · Univ 0`); `STATUS` derivado (v1: `● Transmitindo` quando `state.status == open` e o universo está patchado / `○ Offline` senão — sem Hz; issue 18); `FECHAR` / `APLICAR` → `patch.set_output` + `query.patch`.
- **Popover ADICIONAR FIXTURE** (`setup/modals/AddFixtureModal.tsx`, âmbar): título + def selecionada (`<modelo> · <N> ch`); `QUANTIDADE` (`– N +`); `GRUPO DE DESTINO` select (grupos da 02; default Palco/none); `ENDEREÇO INICIAL (AUTO-PATCH)` `u.aaa` com default `nextFreeAddress` + hint `próximo bloco livre · N canais reservados`; `CANCELAR`/`ADICIONAR` → N× `fixture.add { manufacturer, model, mode, universe, address: base + i*channels, name }` (nome default `<Modelo> NN` sequencial livre) + `group.set_fixtures` quando grupo escolhido (append dos novos) + `query.fixtures/patch/fixture_defs`.
- **Assistente** (`setup/modals/FirstRunModal.tsx`): `SEU PALCO ESTÁ PRONTO!` + `Como deseja começar?`; card âmbar `▲ GERAR CONSOLE AUTOMÁTICO` com os 3 bullets do design — **desabilitado** (title TODO issue 14); card `COMEÇAR COM TELA LIMPA` (fecha); reabre enquanto o projeto não tiver fixtures? (v1: abrir quando `fixtures.length == 0` e nunca mais na sessão).
- Fechamento de modal: X, `esc`, click fora.

## Critérios

- Testes: edição de patch/nome/modo emite os comandos; lote excluir/reendereçar; popover calcula endereços sequenciais e quantidade; modal de saídas emite `patch.set_output`; esc limpa seleção.
- Comparação visual com os quadros 05 e 06.
