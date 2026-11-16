# F1.1 — VC no engine

Type: implement
Status: done
Blocked by: —

## Escopo

Modelo + operação da Virtual Console no engine: Button (Toggle/Flash/Blackout/StopAll), Slider (Level/Playback/Submaster/GlobalTransition), SpeedDial (com presets e `Factor`), Frame/SoloFrame (páginas), Label, Grand Master; injeção por tick como DMXSource. Entradas externas fora do v1 (mouse/teclado = UI). Ref.: `research/03-corpus-qxw.md` §2.3 · `research/05-arquitetura-engine-rust.md` §5.

## Notes

- **Spec**: `notes/f11-semantica-vc.md` (313 linhas) — com as decisões do Eric: `Factor` do SpeedDial multiplica o **tempo** (replicar verbatim); Level+Monitor fora do v1.
- **Entregue**:
  - `mastertimer.rs`: orquestração do tick — cenas rodando (start drena no mesmo tick com `write` imediato; stop → fade-out antes do tick seguinte), cenas em flash (DMXSource próprio), fontes Playback → Level, `stop_all`/`fade_and_stop_all` (quirk do `postRun` replicado), blackout (buffer trocado: HTP→0, LTP→último), GM (valor + modos, recompute), páginas (estado puro), SpeedDial (dial+presets+`Factor` aplicado às velocidades **persistentes** da função), estados do botão (0/127/255).
  - `vc.rs`: parse completo dos widgets v1 do XML real (Button/Slider/SpeedDial/Frame/Label), SpeedDial com presets (`Factor`) e funções, Level com clamp+`AutoRemove` em LTP, Playback com contador de 5 + `adjustIntensity`.
  - `scene.rs`: `intensity` (`adjustIntensity`), `duration`, `flash`/`unflash`, `parentFunctionId` nos faders; `universe.rs`: `fade_out_function_faders`.
- **Vetores V1–V7 verdes** (Level 128/32/224; Playback 51→40; flash vence LTP e HTP exige ForceLTP; toggle; SpeedDial 818×2→1636; blackout/GM 128→100/páginas; transição global 51→1000 ms) + estados do botão + casos inertes.
- **Fidelidades preservadas** (§9): Submaster não escreve canal; página/disable não desligam DMX; flash de cena rodando sem fader; transição global vaza ao apagar o slider (TODO replicado — sem API de remoção no v1); velocidade do SpeedDial é persistente na função.
- **Fora do v1** (registrado): `<Input>`/feedback (preservados no XML), teclas (UI), XYPad/CueList/Clock/AudioTriggers/Animation, SimpleDesk.
