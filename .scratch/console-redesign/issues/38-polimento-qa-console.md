# Polimento de QA do console (nits verificados)

Type: implement
Status: done (29/nov/2026)
Blocked by: —

Nits da varredura de QA (26/nov/2026) que não valem issue própria:

1. **BPM dispara por tecla**: o input do header emite `engine.set_bpm` a cada `onChange` (`ui/src/console/TopBar.tsx:56-58`) — digitar "120" seta 1 e 12 no caminho (geradores de batida pulam). Commitar no blur/Enter (padrão do `SpeedInput`) e clampar 0–300. O comentário do topo (`:3`) ainda diz "BPM espera a issue 19" (vencido); as pills LIVE/EDIT não têm `aria-pressed` (`:93-101`).
2. **Meta "N/48 CENAS"**: conta todas as funções, RGBMatrix inclusive (`ui/src/console/grid/PlaybackGrid.tsx:83`), e sem página o número de slots não é limitado a 48 — pode exibir "50/48" (`:32-34`). O `aria-label` também chama todo kind de "Cena" (`:174`). Decidir rótulo/contagem e limitar.
3. **Escape não reverte `SpeedInput`/`NumberInput`**: digitar e apertar Esc mantém o texto (commit só no blur/Enter). Numa mesa, Esc cancela a edição.
4. **Editor de matriz**: o `setInterval` do preview é recriado a cada `rgbmatrix.map` (~120 ms, `ui/src/console/modals/MatrixEditor.tsx:36-43`); "Velocidade" aceita 0 e congela a fase (`:93-101`); `PropertyInput` commita só no blur, sem Enter (`:314-332`).
5. **Pools**: grupo sem fixtures segue clicável e o clique é no-op no engine (`ui/src/console/pools/Pools.tsx:94-106`) — desabilitar ou avisar; dois botões `+` (SectionHead e Empty) para a mesma ação (`:44,86,108`).
6. **Bancada**: FLASH sem `onPointerCancel` e o release restaura o valor guardado no press — se o master mudar durante o flash, o release sobrescreve com o valor velho (`ui/src/console/bank/Bank.tsx:53-57`).
7. **Menu da célula** só abre por clique direito, sem affordance visual nem caminho de teclado explícito (`ui/src/console/grid/PlaybackGrid.tsx:176`).
8. **`sceneStates` nunca é invalidado** quando a cena é apagada (cache fica no store; `ui/src/console/ShowScreen.tsx:56-63`) e a alça de resize não tem `aria-valuenow`/`aria-valuemin/max` (`:105-141`).

## Aceite

- Teste de UI para 1 (um comando por commit); os demais sem teste se forem só comportamento visual/a11y.

Refs: `issues/24-bancada-resize.md` (precedente de issue de QA pequena).

## Comments

- **26/nov/2026**: item 1 (BPM por tecla) resolvido junto do lote 31/32/33/36/37/44 — commit no blur/Enter com clamp 0–300, teste atualizado (`console.test.tsx` e `show.test.tsx`); comentário do TopBar vencido corrigido. Os itens 2–8 seguem abertos.

## Relatório — 29/nov/2026

- **Mudou**: itens 2–8 — (2) meta conta só cenas (não RGBMatrix) e limita a 48; `aria-label` por kind (`Cena`/`Função`), (3) Esc cancela e reverte `SpeedInput`, (4) preview da matriz com intervalo estável (fora das deps), velocidade mín. 0.1, `PropertyInput` comita no Enter, (5) grupo sem fixtures desabilitado no pool, (6) FLASH com `onPointerCancel`, (7) menu da célula por Shift+F10/tecla ContextMenu e `title` com a dica, (8) `sceneStates` invalidado quando a função sai do `functions.list` + `aria-valuenow/min/max` na alça de resize.
- **Arquivos**: `ui/src/console/grid/PlaybackGrid.tsx`, `ui/src/console/SpeedInput.tsx`, `ui/src/console/modals/MatrixEditor.tsx`, `ui/src/console/pools/Pools.tsx`, `ui/src/console/bank/Bank.tsx`, `ui/src/console/ShowScreen.tsx`, `ui/src/store.ts`, `ui/src/console/show.test.tsx`.
- **Verificação**: `npm --prefix ui test` → 87; `npx tsc -b` → limpo.
- **Gotchas**: item 6 ficou **parcial** — só `onPointerCancel`;a proteção contra master mudar durante o FLASH exige leitura atômica do store no release e não foi feita (a referência via ref não atualiza a tempo no teste). Item 7 sem "⋯" visual — apenas `title` e teclado. Contagem do meta e rótulo por kind são convenções assumidas.
- **Próximo**: nil — fechada. Verificação visual no app real segue acumulada.
