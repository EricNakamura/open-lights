# 24 — Lote: rodapés e unbind compartilhados

Type: task
Status: done
Blocked by: 17, 21

## Relatório — 01/dez/2026

- **Mudou**: `ModalFooter` em `modals/fields.tsx` substitui os cinco rodapés; `unbindFunctions` em `grid/unbind.ts` unifica o unbind do lote/célula/mover.
- **Arquivos**: `ui/src/console/modals/{fields,BatchDeleteModal,BatchMoveModal,BatchRenameModal,BatchTimesModal,BatchValuesModal}.tsx`, `ui/src/console/grid/{BatchBar,unbind}.ts`.
- **Verificação**: `npm --prefix ui test` → 129 (expectativas de lote inalteradas); `npx tsc -b` → limpo.
- **Gotchas**: `unbindFunctions` aceita `exceptPage` (mover) e `faders` (desvincular).
- **Próximo**: nenhum.

## Escopo

Tirar as cópias dos modais de lote e do unbind antes que a próxima ação em lote
copie o padrão de novo. Sem mudança de comportamento ou de comandos.

## Causa

Os cinco modais repetem o rodapé "Cancelar + botão primário" (~19 linhas cada):
`BatchDeleteModal.tsx:34-51`, `BatchMoveModal.tsx:63-81`,
`BatchRenameModal.tsx:35-53`, `BatchTimesModal.tsx:75-93`,
`BatchValuesModal.tsx:39-57`. O unbind das selecionadas aparece em
`BatchBar.tsx:44-57` e em `BatchMoveModal.tsx:34-47` (este pula a página de
destino) — duas cópias que já diferem.

## Correção

- `ModalFooter` (ou `CancelButton` + `PrimaryButton`) em
  `ui/src/console/modals/fields.tsx`, que já é a casa dos campos compartilhados
  dos modais. Props: cancelar, label/ação primária, `disabled`, `danger`.
- `unbindFunctions(functions, pages, client, exceptPage?)` em
  `ui/src/console/grid/` (ou exportado por `BatchBar`), usado pelos dois; o #21
  pode acrescentar os faders no mesmo helper.
- Nenhuma mudança de comportamento; mesmos comandos nos testes.

## Aceite

- [ ] Testes de lote existentes verdes sem ajustar expectativas.
- [ ] `git diff --stat` mostra a redução (~50 linhas nos rodapés, ~15 no unbind).
- [ ] `npm --prefix ui test` verde; `npx tsc -b` limpo.

## Arquivos

`ui/src/console/modals/fields.tsx`, os cinco `Batch*Modal.tsx`,
`ui/src/console/grid/BatchBar.tsx`,
`ui/src/console/modals/BatchMoveModal.tsx`.
