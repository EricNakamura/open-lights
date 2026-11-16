# F0.4 — Núcleo de funções e universos

Type: implement
Status: done
Blocked by: 02, 03

## Escopo

Faders (FadeChannel/GenericFader), HTP/LTP, GM, blackout; Scene v1 (fades do fork). Ref.: `research/05-arquitetura-engine-rust.md` §5–6.

## Notes

- **Spec de semântica** (`notes/f04-semantica-nucleo.md`, 770 linhas; 8 vetores verificados por réplica compilada) + **catálogo de presets** verbatim (`channel_preset.rs`, 71).
- **1/3**: `fadechannel.rs` — fórmula truncada, flags, canais MSB/LSB, `ready`/`elapsed`; vetores V1–V3 (127,5 → **127** ✓).
- **2/3**: `universe.rs` — máscaras HTP/LTP por grupo (+forçados), `write`/`writeMultiple`/`writeBlended` (Normal), preGM/postGM com GM (`Reduce`/`Limit`; `Intensity`/`AllChannels`), reset + `zero_intensity_channels` por ranges, `hasChanged`; V4/V5/V8.
- **3/3**: `doc.rs` (runtime: defs → grupos/defaults por endereço, `<Group>` explícito vence o preset, **primária vence sobreposição**, flags de canal, grupos de canais) + `scene.rs` (start do pre-GM com `CrossFade`, fade por canal, expansão de `ChannelGroupsVal`, stop com `fadeOut 0` → 20 ms, transição global) + lista de faders no `Universe` (prioridade/FIFO, `process_faders`).
- Testes ponta a ponta: V1 pela pipeline real (`5/51/127/255`) e o `Legacy.qxw` (9 fixtures, máscaras corretas, 4 grupos de canais).
