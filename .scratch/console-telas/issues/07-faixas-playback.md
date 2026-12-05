# 07 — Faixas no playback: uma linha por categoria (ou grupo)

Type: task
Status: resolved
Blocked by: —

## Relato (Eric, 01/dez/2026)

> "cada linha de células eu posso atrelar um grupo ou tipo de células… para
> controlar dimmer eu tenho uma página, para cor outra, para os efeitos outra;
> na hora do show fica complexo."

O wizard de cenas cria **uma página por categoria** (`Dimmer`, `Cores`,
`Moves`, `Strobo`, `Matrizes` — `category_page` no host) e a grade mostra
**uma página por vez** (11×3). Trocar de categoria custa ‹/› e some com o
contexto do que estava na tela.

## Referência MA3

- O **preset pool** da MA3 é filtrado pela seleção e mostra os feature groups
  (Dimmer/Color/Position/…) na mesma tela — não se troca de página para ir de
  dimmer a cor.
- **Layouts** colocam qualquer executor/preset em qualquer lugar; **páginas**
  são para músicas/looks, não para categorias.

## Proposta (fase 1) — faixas por página

- A grade passa a ter **3 linhas**, cada uma vinculada a uma **página** (ou
  livre). Ex.: linha 1 = Dimmer, linha 2 = Cores, linha 3 = Moves.
- Cabeçalho de cada linha: nome da página + menu (trocar a página / Livre).
- ‹/› desloca a **janela** das 3 páginas (atalho); o menu da linha sobrepõe.
- Persistência no `.qxw` como extensão
  `<ConsoleView><Row Index="0" Page="1"/></ConsoleView>` (o fork ignora, como
  `<ConsolePage>`).
- STORE/mover/arrastar continuam por linha (o `pageId` da célula é o da linha).
- Sem página vinculada, a linha é livre (células manuais, comportamento atual).

## Proposta (fase 2) — faixa por grupo / pool pela seleção

- O engine expõe os **grupos que cada função toca** (`functions.list.groups`).
- A linha pode ser vinculada a um **grupo** (mostra as funções que tocam o
  grupo) ou a grade ganha um modo **Pool** (filtra pela seleção do programmer,
  agrupado por categoria) — o preset pool da MA3.
- É o que mais reduz cliques no busking; fica para depois da fase 1.

## Aceite (fase 1)

- Com as páginas Dimmer/Cores/Moves, ver as três na mesma tela e disparar
  dimmer, cor e efeito sem trocar de página.
- A vinculação sobrevive a salvar/reabrir.
- Nenhuma regressão em STORE, mover, arrastar e seleção em lote.

## Fora

- Fase 2 (grupo/pool) e reordenar linhas.

## Answer

Fase 1 implementada em 01/dez/2026.

- **Modo Faixas**: seletor **Páginas / Faixas** no cabeçalho da grade. Em Faixas,
  a grade mostra **3 linhas**, cada uma com o nome da página e as 11 primeiras
  células dela (slots 0–10); o cabeçalho vira `PLAYBACK · FAIXAS`.
- **Menu da faixa**: o nome da página abre um menu para trocar a página da linha
  (ou "Sem página"); ‹/› deslocam a janela das 3 páginas.
- **Operações por linha**: STORE, mover, vincular e arrastar usam a página da
  linha (o `pageId` da célula é o da faixa); a seleção em lote continua por
  função. Shift+clique em faixas soma (o intervalo por slot não faz sentido
  entre páginas).
- **Persistência**: `localStorage` por projeto (`openlights.view:<projeto>`),
  como a altura da bancada e o palco; o `.qxw` segue sendo a fonte das páginas.
- **Nova página** em faixas entra na primeira linha vazia (ou na última).

Limitação declarada: a faixa mostra os slots 0–10 da página; páginas com mais
 de 11 células usam o modo Páginas. Fase 2 (linha por grupo / pool pela seleção)
segue em aberto.

Arquivos: `ui/src/console/grid/view.ts` (novo), `PlaybackGrid.tsx`,
`ShowScreen.tsx`, `show.test.tsx`.

Testes: UI 161 (4 novos); tsc/build limpos.
