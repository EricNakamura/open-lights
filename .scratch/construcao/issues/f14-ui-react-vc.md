# F1.4 — UI React — VC

Type: implement
Status: open
Blocked by: F1.2

## Escopo

Frontend React+Vite: widgets operáveis da VC (Button, Slider, SpeedDial, Frame, Label, GM), páginas, blackout/panic, modos Design/Operate. Ref.: `research/06-protocolo-ui-engine.md` §4.

## Notes

- **Fatia a (feita)**: protocolo completo para a UI — `engine.set {mode}` (Design gateia os widgets da VC e Operate roda o autostart, `doc.cpp:358-372`), `engine.load_project`/`engine.save_project` (executados pelo loop com filesystem, `ProjectRequest`), `simpledesk.*`, `query.state/widgets/functions/channels`, `subscribe` (transporte: assinatura por conexão, união no servidor) + stream `channels.values` a 25 Hz. Layout da VC (`protocol/layout.rs`): árvore achatada com geometria/aparência/atributos (24 widgets no corpus). Smoke real do `serve` com Node WS: handshake → mode operate → widgets 24 → press do botão 2 → canais 255 → stream 27 frames → Simple Desk 200 (`.scratch/construcao/notes/f14/smoke-serve.mjs`).
- **Falta**: o frontend em `ui/` (Vite + React + TS) com o cliente WS, o store e os widgets; teclas (`<Key>`) e presets de dial na UI.
