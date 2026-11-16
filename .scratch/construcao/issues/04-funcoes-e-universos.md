# F0.4 — Núcleo de funções e universos

Type: implement
Status: claimed
Blocked by: 02, 03

## Escopo

Faders (FadeChannel/GenericFader), HTP/LTP, GM, blackout; Scene v1 (fades do fork). Ref.: `research/05-arquitetura-engine-rust.md` §5–6.

## Notes

- **Fatia A (em andamento)**: extração da semântica exata do C++ (fórmulas, ordem do tick, vetores de teste) → `notes/f04-semantica-nucleo.md`; depois o porte fader + universos + GM + Scene.
- **Spec de semântica pronta** (`notes/f04-semantica-nucleo.md`, 770 linhas; 8 vetores verificados por réplica compilada — ex.: 0→255 em 1 s = 5/51/127/249/255). Achados-chave: fade math 100% upstream; truncamento (não arredondamento); `elapsedMs` medido **por universo** no C++; 4 deltas do fork no núcleo. **Catálogo de presets portado** (`channel_preset.rs`, 71 presets, verificado contra o `switch` do C++).
- **Decisão do Eric (feita)**: um `frame_dt_ms` por frame para todos os universos (divergência deliberada, registrada no desenho 05 §3).
- **Porte iniciado (1/3)**: `fadechannel.rs` — fórmula truncada, flags, canais MSB/LSB, `ready`/`elapsed`; testes com os vetores V1–V3 da spec (127,5 → **127** ✓).
- **Porte 2/3**: `universe.rs` — máscaras HTP/LTP por grupo (+forçados), `write`/`writeMultiple`/`writeBlended` (Normal), preGM/postGM com GM (`Reduce`/`Limit`; `Intensity`/`AllChannels`), reset + `zero_intensity_channels` por ranges, `hasChanged` (memcmp com cache); testes V4/V5/V8 + forçados.
- **Porte 3/3 (a)**: `genericfader.rs` — `write` por tick (`[A]`–`[G]`: SetTarget/AutoRemove, morph `CrossFade`, escala por intensidade, Override/Flashing, remoções) + `setFadeOut` do fork; testes V6/V7, add-HTP, paused. Lição embutida nos testes: o tick é **zero de intensidade → faders**.
- **Falta (3/3b)**: runtime de fixtures (`Doc`: `.qxf` → grupos/defaults por endereço, primária na sobreposição) + `scene.rs` (`processValue`/`handleFadersEnd`). Aí a F0.4 fecha.
