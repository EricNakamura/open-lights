# F3 — Listas e movimento (v2)

Type: implement
Status: done (29/nov/2026) — chaser (F3a) + EFX; Cue List/Simple Desk superseded pelo console (decisão do Eric); editor de chaser fica como follow-up
Blocked by: F2

## Relatório — 29/nov/2026

- **Decisões do Eric**: **Cue List e Simple Desk completo** eram widgets/telas da VC, que saiu do app (quarentena pela issue 22 do `console-redesign`) — registrados como **superseded**; o DESK do SETUP cobre o override por canal. **EFX: portar agora**.
- **EFX (feito)**: `packages/engine/src/efx.rs` — porte de `efx.{h,cpp}` + `efxfixture.{h,cpp}`: 10 algoritmos (Circle/Eight/Line/Line2/Diamond/Square/SquareChoppy/SquareTrue/Leaf/Lissajous), `Direction`/`StartOffset` (EFX e por fixture), `rotateAndScale` (Width/Height/Rotation/Offset), fade-in do padrão, `RunOrder` Loop/PingPong/SingleShot, propagação Parallel/Serial/Asymmetric (`timeOffset`), modos PanTilt/Dimmer/RGB (gradiente RGB do fork), valores em DMX cru com MSB+LSB. Integrado ao `MasterTimer` (`efx_defs`, `RunningFunction::Efx`, write por tick, postRun com fade-out, intensidade). `IsRelative` aplicado como soma ao valor corrente (o flag `Relative` do fader não existe no nosso `GenericFader`).
- **Protocolo/UI**: `query.efx` → `efx.state`, `efx.set_property` (algoritmo/geometria/velocidades/propagação/relativo) → host `efx_set_property` + `reload_efx`; editor `EfxEditor.tsx` no console (menu da célula → "Editar efeito…"), campos com commit no blur/Enter.
- **Verificação**: `cargo test --workspace` → engine 147, protocol 25, cli 15, artnet 32; `npm --prefix ui test` → 90; `npx tsc -b` limpo.
- **Follow-up declarado**: editor de **passos de chaser** na UI (criar/remover/ordenar passos) — a F3a entregou o engine; a UI não cria funções (só cenas pelo console). XY Pad também era widget da VC (superseded).
- **Próximo**: nil para a fase; follow-up do editor de chaser quando o Eric quiser.

## Escopo

Chaser/Cue List/Collection (F2 do inventário) + Simple Desk completo; EFX + XY
Pad (F5 do inventário). Gate: chaser/cue list com fades e batidas; EFX por N
ticks idêntico. Ref.: `docs/plano-de-construcao.md` §F3.

## Notes

### F3a — Chaser (feita)

- **Spec**: `notes/f3a-chaser.md` (semântica portada de `chaserrunner.cpp`,
  achados do gate: `Hold` = duração − fadeIn; Beats não converte fades do
  membro; grade de batidas). Port: `packages/engine/src/chaser.rs` (template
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
