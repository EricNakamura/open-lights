# 21 — Desvincular limpa também os faders

Type: task
Status: done

## Relatório — 01/dez/2026

- **Mudou**: Desvincular (lote e menu da célula) limpa células **e** faders via `unbindFunctions`; `faders` desce de `ShowScreen` → `PlaybackGrid` → `BatchBar`.
- **Arquivos**: `ui/src/console/grid/unbind.ts` (novo), `ui/src/console/grid/{PlaybackGrid,BatchBar}.tsx`, `ui/src/console/ShowScreen.tsx`, `ui/src/console/grid/batch.test.tsx`.
- **Verificação**: `npm --prefix ui test` → 129 (lote e menu da célula); `npx tsc -b` → limpo.
- **Gotchas**: "Mover para página" não mexe nos faders (só células), como antes.
- **Próximo**: validar no app real (Chaser no fader 3 + célula).

## Escopo

"Desvincular" (lote e menu da célula) remove as células **e os faders** das
funções selecionadas, como a issue 15 pede ("remove as células/faders").

## Causa

`BatchBar.unbind` (`ui/src/console/grid/BatchBar.tsx:44-57`, linhas do commit
77a493a) só percorre `pages[].cells`; `state.consoleFaders` não é tocado. O menu
da célula (`PlaybackGrid.tsx:438-448`) também só limpa a célula. Caso: um Chaser
no fader 3 e numa célula; Desvincular limpa a célula (ou o fill a repõe) e o
fader 3 continua controlando a função.

## Correção

- Passar `faders={state.consoleFaders}` de `ShowScreen` → `PlaybackGrid` →
  `BatchBar` (e usar no `onUnbind` do `CellMenu`).
- Para cada fader cuja `function` está nas selecionadas:
  `console.set_fader { slot: fader.slot, function: null, mode: fader.mode }`
  (o `mode` é ignorado quando `function` é null).
- Compartilhar a varredura com o helper do #24 quando ele existir.

## Aceite

- [ ] Teste em `batch.test.tsx`: `console.list` com
  `faders: [{ slot: 2, function: 1, mode: "Intensity", value: 0 }]` e célula
  A@0; selecionar A e Desvincular → `console.set_cell ... null` **e**
  `console.set_fader { slot: 2, function: null, mode: "Intensity" }`.
- [ ] Teste do menu da célula: Desvincular numa função com fader emite os dois
  comandos.
- [ ] `npm --prefix ui test` verde.

## Arquivos

`ui/src/console/ShowScreen.tsx`, `ui/src/console/grid/PlaybackGrid.tsx`,
`ui/src/console/grid/BatchBar.tsx`, `ui/src/console/menus/CellMenu.tsx`,
`ui/src/console/grid/batch.test.tsx`, `ui/src/console/show.test.tsx`.
