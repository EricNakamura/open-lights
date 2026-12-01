# 22 — Barra Lote não desloca a grade

Type: task
Status: done

## Relatório — 01/dez/2026

- **Mudou**: a barra **Lote** renderiza depois da grade; aparecer/sumir não desloca as células.
- **Arquivos**: `ui/src/console/grid/PlaybackGrid.tsx`, `ui/src/console/grid/batch.test.tsx`.
- **Verificação**: `npm --prefix ui test` → 129 (ordem no DOM); `npx tsc -b` → limpo.
- **Gotchas**: nenhum.
- **Próximo**: conferir no app real que o primeiro Ctrl+clique não move as células.

## Escopo

A barra **Lote** aparece e some com a seleção, mas não pode empurrar as células
para baixo: o primeiro Ctrl+clique desloca a grade ~40 px e o clique seguinte
erra a célula.

## Causa

A `BatchBar` é inserida entre o cabeçalho e a grade só quando há seleção
(`ui/src/console/grid/PlaybackGrid.tsx:351-376`, linhas do commit 77a493a).

## Correção

Renderizar a barra **depois** da grade (ou reservar a altura dela o tempo todo).
Sem mudança de estilo/tokens; os modais continuam iguais.

## Aceite

- [ ] Teste de ordem no DOM: o nó da grade vem antes do botão "Menu de lote"
  (`compareDocumentPosition`); adicionar 1 selecionada não muda a ordem.
- [ ] Conferir no app real que o primeiro Ctrl+clique não move as células.
- [ ] `npm --prefix ui test` verde.

## Arquivos

`ui/src/console/grid/PlaybackGrid.tsx`, `ui/src/console/grid/batch.test.tsx`.
