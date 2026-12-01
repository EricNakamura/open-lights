# 16 — Fill da página 0 considera os vínculos de todas as páginas

Type: task
Status: done

## Relatório — 01/dez/2026

- **Mudou**: `consoleSlots` saiu para `grid/slots.ts` e o fill da página 0 usa a união dos vínculos de **todas** as páginas; mover/desvincular na página 0 não devolve a função pelo fill.
- **Arquivos**: `ui/src/console/grid/slots.ts` (novo), `ui/src/console/grid/PlaybackGrid.tsx`, `ui/src/console/grid/batch.test.tsx`.
- **Verificação**: `npm --prefix ui test` → 129 (teste novo do fill); `npx tsc -b` → limpo.
- **Gotchas**: o fill continua só na página 0 (índice 0); páginas seguintes seguem explícitas.
- **Próximo**: validar no app real (mover uma cena da página 0 para a 2 e conferir que ela não volta).

## Escopo

"Mover para página…" e "Desvincular" não tiram uma função da página 0: ela volta
para a grade pelo preenchimento automático (fill). O fill da página 0 só deve
puxar funções **sem vínculo em nenhuma página**.

## Causa

`consoleSlots` (`ui/src/console/grid/PlaybackGrid.tsx:47-76`, linhas do commit
77a493a) monta `used` só com `bound` — as células da página atual — e o loop de
fill (62-73) preenche qualquer função que não tenha célula **nesta** página. Ao
mover A da página 0 para a página 2, `console.set_cell` limpa a célula da página
0, mas o fill recoloca A na primeira lacuna. O mesmo acontece com "Desvincular"
na página 0.

## Correção

- Passar todas as páginas para `consoleSlots` (`PlaybackGrid.tsx:145`).
- `used` = união de `page.cells[].function` de **todas** as páginas; o fill da
  página 0 não inclui função vinculada em outra página (continua pulando as
  vinculadas na própria).
- Manter `bound` da página para slot/`count` (não mudar a geometria).
- Atualizar o comentário do topo: "sem vínculo" = sem vínculo em nenhuma página.
  O caso de migração sequencial (uma página só) continua igual.

## Aceite

- [ ] Teste novo em `ui/src/console/grid/batch.test.tsx` (ou `show.test.tsx`):
  páginas 0 e 1; A@0 na página 0; mover A para a página 1 (dois
  `console.set_cell`); aplicar o `console.list` resultante e conferir que A
  **não** aparece na página 0 e aparece na página 1.
- [ ] Regressão: com uma página só, A@0 + B solta continua mostrando B na
  lacuna (o teste "slots estáveis com lacunas" da issue 12 segue verde).
- [ ] `npm --prefix ui test` verde; `npx tsc -b` limpo.

## Arquivos

`ui/src/console/grid/PlaybackGrid.tsx`, `ui/src/console/grid/batch.test.tsx`
(ou `ui/src/console/show.test.tsx`).
