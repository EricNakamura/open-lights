# 02 — Stage como sobreposição (PiP) e clique seguro

Type: task
Status: resolved
Blocked by: 01 (mesmo `ShowScreen`)

## Relato (QA do Eric, 01/dez/2026)

Achados no `ui/src/console/stage/StageView.tsx` (E8):

- **[CRÍTICO]** `onPointerUp` seleciona o que estiver dentro da caixa — um
  clique sem arraste gera caixa de tamanho zero e chama `onSelect([])`: um toque
  acidental no palco **limpa a seleção** no meio da passagem de som.
- **[ERGONOMIA]** Não há como selecionar um aparelho: só marquee.
- **[VISUAL]** `preserveAspectRatio="none"` sobre `viewBox` fixo 1000×240
  deforma os círculos em elipses; a seta de Pan/Tilt usa DMX cru (sem
  invert/swap) e a cor ignora CMY (cabeça CMY aparece branca).
- **[CUSTO]** Com a gaveta aberta assina **todos** os universos a 25 Hz e
  re-renderiza o SVG inteiro a cada frame, mesmo sem ninguém olhar.

## Correção (desenho fechado)

**Novo `ui/src/console/stage/StagePanel.tsx`** — moldura flutuante:
- `STAGE_SIZES = { strip: 360×112, medium: 520×200, large: 760×300 }`,
  `STAGE_HEADER = 22`, `STAGE_MARGIN = 12`, `StagePosition = {right, bottom}`.
- `absolute z-20` dentro do host da grade (o `ShowScreen` envolve a grade num
  `relative` e o PiP fica por cima); cabeçalho arrastável com `setPointerCapture`
  (try/catch), botões P/M/G (`aria-pressed`) e fechar.
- Arraste: `right = start.right - dx`; **`bottom = start.bottom - dy`**
  (`bottom` cresce para cima; com `+dy` o arraste vertical fica invertido).
  Clamp com `bounds()`; `null` (jsdom) = sem clamp.
- Botões do cabeçalho não iniciam arraste (`closest("button")`).

**`StageView.tsx` reescrito**:
- Recebe `width`/`height` e usa `viewBox="0 0 w h"` (com w/h medidos) e
  `preserveAspectRatio="none"` → escala uniforme (sem elipses). `ResizeObserver`
  opcional corrige o tamanho real (guardado por `typeof ResizeObserver !==
  "undefined"` para o jsdom).
- Clique: guarda `{start, last, moved, additive}` em ref; `pointerup` usa a
  **última posição do `pointermove`** (o `up` pode vir sem coordenadas).
  - sem arraste + acerto (`nearestFixture`, raio `clamp(min(w,h)*0.075, 6, 20)`):
    seleciona; com Shift/Cmd/Ctrl soma ou tira;
  - sem arraste + vazio: **nada** (Cmd/Ctrl limpa);
  - com arraste: marquee (união quando aditivo).
- Cor: RGB; senão CMY convertido (`255 - c`); senão `White`. RGBW soma o branco
  (clamp). Âmbar/UV aproximados por branco (declarado como follow-up).
- Seta: `Pan`/`Tilt` com `invert`/`swap`; comprimento `14 * clamp(min(w,h)/240, 0.5, 1.5)`.
- Badge **BLIND PREVIEW** mantido.

**`ShowScreen.tsx`** — estados `stageOpen`/`stageSize`/`stagePos` com memória
por modo em `localStorage` (`openlights.stage.open|size|pos.<mode>`), palco
**fechado por padrão**, assinatura a **15 Hz** (`STAGE_HZ`) só com o PiP montado,
e a tecla V persistindo o estado.

## Testes (show.test.tsx, describe `SHOW · Stage View (PiP)`)

Stub de `getBoundingClientRect` no `<svg>` (520×178). Com 2 fixtures sem
`position`, as posições são `(24, 89)` e `(496, 89)`:

- clique em `(24, 89)` → `programmer.select {fixtures: [0], toggle: false}`;
- clique em `(300, 40)` sem modificador → **nenhum** comando;
- mesmo ponto com Ctrl → `{fixtures: [], toggle: false}`;
- arraste de `(10,10)` a `(510,170)` → `{fixtures: [0, 1]}`;
- E8: botão "PALCO" e `subscribe {channels: [0], channels_hz: 15}`.

## Aceite

- PiP abre sobre a grade, lembra aberto/tamanho/posição por modo e não empurra
  layout nenhum; arraste vertical no sentido do dedo.
- Círculos redondos em qualquer proporção; CMY colorido.
- Clique no vazio não perde seleção; clique no aparelho seleciona.

## Fora

- Mover fixtures no palco, 16 bits no vetor, `PanMax`, receitas do E8.

## Answer

Implementado em 01/dez/2026.

- Novo `ui/src/console/stage/StagePanel.tsx`: moldura `absolute z-20` sobre a
  grade (o `ShowScreen` envolve a grade num `relative`), `STAGE_SIZES`
  (strip 360×112 / medium 520×200 / large 760×300), `STAGE_HEADER` 22,
  `STAGE_MARGIN` 12. Cabeçalho arrastável com `setPointerCapture` (try/catch),
  botões P/M/G (`aria-pressed`) e fechar; botões não iniciam arraste
  (`closest("button")`). Arraste em `right`/`bottom` (`bottom = start.bottom -
  dy`) com clamp pelo host (sem host medível, sem clamp).
- `StageView` reescrito: mede a própria caixa (`ResizeObserver` quando existe,
  senão a medida do mount) e usa `viewBox="0 0 w h"` — escala uniforme, sem
  elipses. Clique guarda `{start, last, moved, additive, clear}`; `pointerup`
  usa a última posição do `pointermove`. Acerto por `nearestFixture` (raio
  `clamp(min(w,h)*0.075, 6, 20)`): clique seleciona (Shift/Cmd/Ctrl soma ou
  tira), vazio não mexe (Cmd/Ctrl limpa), arraste faz marquee (união quando
  aditivo). Cor RGB (RGBW soma branco) → CMY (`255 - c`) → branco; seta de
  Pan/Tilt com `invert`/`swap` e comprimento proporcional. Badge BLIND
  PREVIEW mantido.
- `ShowScreen`: `stageOpen`/`stageSize`/`stagePos` com memória por modo em
  `localStorage` (`openlights.stage.open|size|pos.<mode>`), fechado por
  padrão, assinatura a **15 Hz** (`STAGE_HZ`) só com o PiP montado, e a tecla V
  persistindo o estado.

Testes (`describe SHOW · Stage View (PiP)`): clique no aparelho, vazio inerte,
Ctrl no vazio limpa, Shift soma/tira, marquee, memória por modo e E8 (PALCO +
`subscribe {channels: [0], channels_hz: 15}`). `npm --prefix ui test` → 148;
`npx tsc -b` limpo; build ok.
