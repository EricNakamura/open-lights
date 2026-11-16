# F1.1 — VC no engine

Type: implement
Status: claimed
Blocked by: —

## Escopo

Modelo + operação da Virtual Console no engine: Button (Toggle/Flash/Blackout/StopAll), Slider (Level/Playback/Submaster/GlobalTransition), SpeedDial (com presets e `Factor`), Frame/SoloFrame (páginas), Label, Grand Master; injeção por tick como DMXSource. Entradas externas fora do v1 (mouse/teclado = UI). Ref.: `research/03-corpus-qxw.md` §2.3 · `research/05-arquitetura-engine-rust.md` §5.

## Notes

- Spec de semântica em extração (`notes/f11-semantica-vc.md`): estado por widget, `writeDMX`, start/stop/flash de funções, blackout/panic, e o que o protocolo (F1.2) precisa expor.
