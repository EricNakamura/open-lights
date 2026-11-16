# F0.4 — Núcleo de funções e universos

Type: implement
Status: claimed
Blocked by: 02, 03

## Escopo

Faders (FadeChannel/GenericFader), HTP/LTP, GM, blackout; Scene v1 (fades do fork). Ref.: `research/05-arquitetura-engine-rust.md` §5–6.

## Notes

- **Fatia A (em andamento)**: extração da semântica exata do C++ (fórmulas, ordem do tick, vetores de teste) → `notes/f04-semantica-nucleo.md`; depois o porte fader + universos + GM + Scene.
- **Spec de semântica pronta** (`notes/f04-semantica-nucleo.md`, 770 linhas; 8 vetores verificados por réplica compilada — ex.: 0→255 em 1 s = 5/51/127/249/255). Achados-chave: fade math 100% upstream; truncamento (não arredondamento); `elapsedMs` medido **por universo** no C++; 4 deltas do fork no núcleo. **Catálogo de presets portado** (`channel_preset.rs`, 71 presets, verificado contra o `switch` do C++).
- **Decisão pendente do Eric**: `elapsedMs` por universo (C++) vs um `frame_dt_ms` por frame no Rust (recomendação: unificado).
