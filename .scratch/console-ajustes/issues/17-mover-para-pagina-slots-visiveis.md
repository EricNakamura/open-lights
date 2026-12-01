# 17 — Mover para página: ocupação do destino usa os slots visíveis

Type: task
Status: done
Blocked by: 16

## Relatório — 01/dez/2026

- **Mudou**: `BatchMoveModal` calcula os slots visíveis do destino com o mesmo `consoleSlots` da grade (fill incluso); funções visíveis contam como "já estão nesta página" e o primeiro slot livre é o primeiro vazio visível (33–47 quando cheio).
- **Arquivos**: `ui/src/console/modals/BatchMoveModal.tsx`, `ui/src/console/grid/BatchBar.tsx`, `ui/src/console/grid/PlaybackGrid.tsx`, `ui/src/console/grid/batch.test.tsx`.
- **Verificação**: `npm --prefix ui test` → 129 (A/B/C + X → slot 3; já visível desabilita; destino cheio desabilita); `npx tsc -b` → limpo.
- **Gotchas**: o modal recebe todas as `functions` do projeto (o fill depende delas).
- **Próximo**: validar no app real (mover X para a página 0 e conferir A@0, B@1, C@2, X@3).

## Escopo

"Mover para página…" não pode escolher slots que a página 0 está mostrando pelo
fill, nem dizer que há 48 livres; funções já visíveis no destino contam como
"já estão nesta página".

## Causa

`BatchMoveModal` (`ui/src/console/modals/BatchMoveModal.tsx:25-32`, linhas do
commit 77a493a) calcula `occupied`/`already` só de `page.cells`. A página 0
também exibe funções soltas preenchidas, então `free` começa em 0 mesmo com
A/B/C visíveis, e uma função visível na página 0 não é reconhecida como "já
está".

Caso concreto: página 0 sem células mostra A@0, B@1, C@2; página 1 tem X@0.
Mover X para a página 0 grava X@0 e empurra A/B/C para 1/2/3. O modal diz
"1 função para 48 slots livres" e "as demais funções não mudam de lugar".

## Correção

- Passar todas as `functions` de `PlaybackGrid` → `BatchBar` → `BatchMoveModal`.
- Calcular os slots visíveis da página de destino com o mesmo `consoleSlots` do
  grid (fill = índice 0; com o #16, a função pode ir para um módulo
  `ui/src/console/grid/slots.ts` importado pelos dois).
- `already` = funções visíveis no destino; `free` = slots visíveis vazios (e
  33–47 quando a página visível está cheia), parando em `TOTAL`.
- `toMove` vazio → "As selecionadas já estão nesta página" e aplicar desabilitado.
- Manter o unbind nas outras páginas antes de vincular.

## Aceite

- [ ] Teste novo: o cenário acima (A/B/C na página 0, X na 1) → `console.set_cell`
  com `slot: 3`, não 0; aplicar o `console.list` e conferir A@0, B@1, C@2, X@3.
- [ ] Teste: selecionar B (visível na página 0) e escolher a página 0 → aplicar
  desabilitado com "já estão nesta página".
- [ ] Teste: 48 slots ocupados no destino → aplicar desabilitado.
- [ ] `batch.test.tsx` verde; `npx tsc -b` limpo.

## Arquivos

`ui/src/console/modals/BatchMoveModal.tsx`, `ui/src/console/grid/BatchBar.tsx`,
`ui/src/console/grid/PlaybackGrid.tsx`, `ui/src/console/grid/batch.test.tsx`.
