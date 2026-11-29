# Polimento de QA do console (nits verificados)

Type: implement
Status: needs-triage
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
