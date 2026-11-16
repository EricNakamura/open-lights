# F3 — Listas e movimento (v2)

Type: implement
Status: in progress (F3a chaser feita; falem Cue List, Simple Desk completo e EFX)
Blocked by: F2

## Escopo

Chaser/Cue List/Collection (F2 do inventário) + Simple Desk completo; EFX + XY
Pad (F5 do inventário). Gate: chaser/cue list com fades e batidas; EFX por N
ticks idêntico. Ref.: `docs/plano-de-construcao.md` §F3.

## Notes

### F3a — Chaser (feita)

- **Spec**: `notes/f3a-chaser.md` (semântica portada de `chaserrunner.cpp`,
  achados do gate: `Hold` = duração − fadeIn; Beats não converte fades do
  membro; grade de batidas). Port: `crates/engine/src/chaser.rs` (template
  `Chaser` + `ChaserRun` — o run **possui** as cenas membro; RunOrder
  Loop/PingPong/SingleShot/Random com PRNG determinístico; direção mutável no
  PingPong; `next/previous/set_step_index/tap/pause` para a UI; intensidades por
  passo fora do v1). `MasterTimer`: `chaser_defs`, `RunningFunction::Chaser`,
  write com a batida, `post_run`, `chaser_step(id)`; `BeatClock` do
  `<BeatGenerator Internal BPM>` (carrego do delta como o fork).
- **Testes**: 6 no `chaser.rs` (modos de velocidade, loop com holds, SingleShot
  com fim + fade-out, PingPong com inversão, batidas vs ms, ações next/previous)
  + 2 no `mastertimer` (chaser no timer; a grade de batidas por tick com a
  conversão `fadeIn+hold`).
- **Gate F3a PASSOU** (`notes/gate-f3/`): time, beats e pingpong — 0
  divergências nos três cenários em duas rodadas; `align.py` alinha pelo número
  de divergências do contrato (o `--align` erra 1 frame com fade). O oráculo não
  se reproduz nesses cenários (baseline informativo).

### Falta

- **Cue List**: widget da VC (`VCCueList`) com play/stop/pause/next/prev +
  crossfade (fader lateral), sobre um Chaser (o `FadeControl::Crossfade` já está
  no runner); lado engine: crossfade de cena (blend) e pause de fader.
- **Simple Desk completo**: playback sliders + cue stack + grupos de canais.
- **EFX + XY Pad**: 10 algoritmos, offsets por head, dimmer/pan/tilt/zoom;
  gate por N ticks.
- **Editores** de chaser/efx na UI.
