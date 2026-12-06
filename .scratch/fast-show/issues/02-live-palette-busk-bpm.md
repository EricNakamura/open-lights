# 02 — E2: Live Palette Busking & BPM

Type: task
Status: done

## Relatório — 01/dez/2026

- **Busk bar** no topo do SHOW (dentro da seção, sem painel novo): presets
  Snap / 1/2 Beat / 1 Beat / 2 Beats / 1 Bar / 2 Bars / Manual, com o fade
  efetivo em ms e o BPM atual. `ui/src/lib/music.ts` converte
  `T_beat = 60000 / BPM` (BPM 0 cai em 500 ms).
- **Modo de clique**: no LIVE (STORE desarmado, sem BLIND e sem Shift) a paleta
  aplica ao vivo com `palette.apply { palette_id, fixture_ids, fade_ms }`; no
  EDIT/STORE/BLIND/Shift carrega na edição (`programmer.apply_palette`).
- **Engine**: `MasterTimer::programmer_apply_palette_live` aplica os valores na
  camada do programmer com `programmer_fade_ms`; `programmer_tick` parte do
  valor corrente (`pre_gm`) e interpola a cada tick de 50 Hz.
- **Arquivos**: `packages/protocol/src/{schema,dispatch}.rs` + `README.md`,
  `packages/engine/src/mastertimer.rs`, `ui/src/lib/music.ts`,
  `ui/src/console/{ShowScreen,Pools}.tsx`, `ui/src/protocol.ts` (+ testes).
- **Verificação**: `cargo test --workspace` verde; `npm --prefix ui test` 143.
- **Próximo**: validar no app real a 120 BPM (1 Bar = 2000 ms) e o Tap Tempo
  recalculando as próximas trocas.
