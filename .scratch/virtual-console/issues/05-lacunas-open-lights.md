# Lacunas do VC atual do Open Lights

Type: research
Status: resolved
Blocked by: —

## Question

Inventariar o que já existe no Open Lights para a VC e o que falta para o destino:

- UI (`ui/src/screens/VirtualConsole.tsx`, `ContextMenus/`, `store.ts`, `protocol.ts`): widgets renderizados, interações, estados, layout atual e menus;
- protocolo (`packages/protocol/src/schema.rs`, `layout.rs`): comandos/eventos e campos do `WidgetInfo`; tipos não suportados;
- engine (`packages/engine/src/vc.rs`, `edit.rs`, `workspace.rs`): operação e edição suportadas, round-trip XML;
- testes existentes e fixtures;
- matriz de lacunas contra os 14 tipos e o modelo de edição dos tickets 02–04.

Saída: `.scratch/virtual-console/research/05-lacunas-open-lights.md` e resumo no `## Answer`.

## Answer

- **7 dos 14 tipos não existem**: CueList, XYPad, Animation, Clock, AudioTriggers, Button Matrix e Slider Matrix caem em `kind:"other"` (`layout.rs:108-117`) e são ignorados pelo engine (`vc.rs:183`).
- **Render atual**: frame/soloframe, button, slider, speeddial e label; botão com estados 0/127/255; fallback tracejado para o resto (`VirtualConsole.tsx:139-167`).
- **Opera**: Level/Playback/GlobalTransition, Toggle/Flash e SpeedDial set/preset. **Submaster é inerte**; botão Blackout/StopAll é inerte; `tap` do dial é no-op e mult/div/reset dão erro.
- **Sem SoloFrame exclusivity, páginas na UI ou disable/visible no runtime**: `frame.set_page` só grava o número e qualquer widget aceita press por id; `PagesLoop` não é lido.
- **Dois bugs de parse atingem o `.qxw` real**: SpeedDial e Slider Playback só leem `<Function ID="…">`, mas o QLC grava o id como texto (`Legacy.qxw:499, 536-538` vs `vc.rs:388-395, 449-468`) — no corpus o dial 9 e o slider Playback ficam sem função no engine.
- **Edição existente = arrastar + renomear + `vc.set_function`** (`VirtualConsole.tsx:61-77, 131-137`; `edit.rs:820-930`). Não há add/delete/duplicate/resize/grid/snap/align/z-order/clipboard/undo/páginas/estilo/key.
- **`WidgetInfo` tem 28 campos, mas falta o que o inspetor precisa**: Flash Override/ForceLTP, StopAll fade, intensity, canais do Level, min/max e múltiplas funções do dial, `preset.value`, `PagesLoop`, enable/disable, z-order.
- **Protocolo**: comandos de operação completos, mas só 3 comandos de edição de VC; **sem modos do GM**; eventos de widget só reativos (não há push por tick de Monitoring/páginas); TS sem `frame.next/prev_page` e `engine.fade_and_stop_all`.
- **XML**: a VC é opaca e byte-estável (`workspace.rs:117-138, 339-345`); as edições mutam o `Element`; a serialização é canônica (comentários e whitespace descartados, `xml.rs:61-98`).
- **Testes**: V1–V7 + GM/páginas/Design no engine e render dos 24 widgets do corpus na UI; faltam Submaster, botão Blackout/StopAll, dial tap/mult/div/reset, páginas na UI, edição além de geometry/caption/function e todos os 7 tipos ausentes.
- **A lacuna maior para o destino é o modelo de edição/propriedades** (tickets 07/09/10/13), não o desenho dos tipos.
- **12 decisões abertas** registradas na §8 da pesquisa (eventos, GM, disable/página, Submaster, formato do `WidgetInfo`, contrato de edição, z-order, undo, páginas, Knob, tipos dependentes de engine, parse do XML real).

Pesquisa completa (com `arquivo:linha` e matrizes): [research/05-lacunas-open-lights.md](../research/05-lacunas-open-lights.md).