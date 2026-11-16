# F1.4 — UI React — VC

Type: implement
Status: done
Blocked by: F1.2

## Escopo

Frontend React+Vite: widgets operáveis da VC (Button, Slider, SpeedDial, Frame, Label, GM), páginas, blackout/panic, modos Design/Operate. Ref.: `research/06-protocolo-ui-engine.md` §4.

## Notes

- **Fatia a (feita)**: protocolo completo para a UI — `engine.set {mode}` (Design gateia os widgets da VC e Operate roda o autostart, `doc.cpp:358-372`), `engine.load_project`/`engine.save_project` (executados pelo loop com filesystem, `ProjectRequest`), `simpledesk.*`, `query.state/widgets/functions/channels`, `subscribe` (transporte: assinatura por conexão, união no servidor) + stream `channels.values` a 25 Hz. Layout da VC (`protocol/layout.rs`): árvore achatada com geometria/aparência/atributos (24 widgets no corpus). Smoke real do `serve` com Node WS: handshake → mode operate → widgets 24 → press do botão 2 → canais 255 → stream 27 frames → Simple Desk 200 (`.scratch/construcao/notes/f14/smoke-serve.mjs`).
- **Fatia b (feita)**: frontend em `ui/` (Vite 8 + React 19 + TS): `protocol.ts` (cliente WS com reconexão), `store.ts` (reducer puro dos eventos), `App.tsx` (abas VC/Simple Desk/Monitor, barra com Design/Operate, blackout, panic, GM), `screens/VirtualConsole.tsx` (renderiza o layout real escalado 1920×1080, frames/páginas, botões com os 3 estados, sliders, dial com Factor + presets) e os renderers de fallback. O shell injeta `window.__OPENLIGHTS__` (F1.6).
- **Verificado**: `npm run build` (tsc + vite) + 11 testes vitest — store/reducer, render da VC com **fixture do layout real** vinda do engine (`ui/src/fixtures/legacy-layout.json`: 24 widgets, 18 botões, 3 dials com presets, 1 slider), press/release/preset/set_value em comandos, Simple Desk e Monitor. Screenshot não automatizado (permissão de acessibilidade da máquina).
- **Falta**: teclas (`<Key>`) e o mapeamento de atalhos; edição de widgets (F2).
