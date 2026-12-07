# Fast Show — fluxo Patch → Show pronto

## Destination

Reduzir ~70% do tempo entre patch e show pronto sem mudar o layout macro do
console (`Shell.tsx`: TopBar, ShowScreen, SideDock, Bank, StatusBar). As
entregas encaixam nos slots, menus de contexto, modais e barras existentes.

## Notes

- Invariantes: `packages/engine` (estado + tick 50 Hz sem UI), `packages/protocol`
  (`schema.rs`/`dispatch.rs` = fonte da verdade Rust↔TS) e `ui/src/console`
  (React + WebSocket).
- `.qxw`: extensões degradam graciosamente ou persistem em nós/atributos
  compatíveis (o parser legado em `xml.rs`/`doc.rs` não quebra).
- Execução incremental: um épico por vez, `cargo test --workspace` + testes da
  UI ao final de cada etapa.

## Decisions so far

- **E1** fechado: Direct Store no fader, drag-and-drop para a bancada, UPDATE
  rápido (U) com alvo rastreado no engine e hotkeys globais. Group Master
  virou um modo de fader (`<Fader Group Mode="group">`), reaproveitando a
  máscara de grupo já existente.

## Abertas

Nenhuma — E1–E8 implementados em 01/dez/2026. Follow-ups declarados: receitas
simbólicas do E8 (`source_group_id`/`palette_ref`/`matricks_spec` +
`RebakeGroupRecipes`), modo por fixture do EFX no E7 e o delay por fixture do
matricks no E2.

## Not yet specified

- Prioridade de `Space` (Tap Tempo × GO) além da cue list focada.
- Soft takeover/pickup do MIDI e persistência por dispositivo (E4).
- Degradação do `.qxw` para receitas (`source_group_id`, `palette_ref`,
  `matricks_spec`) no E8.

## Comments

- [01 Direct Store + Update + hotkeys](issues/01-direct-store-update-hotkeys.md):
  `console.store_to_fader`, `programmer.update_active`, `active_edit_target`,
  Group Master e `useConsoleHotkeys`; Rust workspace verde, UI 133, tsc/build
  limpos.
- [02 Busk + BPM](issues/02-live-palette-busk-bpm.md): barra de tempos musicais,
  `palette.apply` com fade e modo LIVE/EDIT.
- [03 Flash + Masters](issues/03-bump-flash-speed-size.md): Flash por fader e
  F1–F8, Speed/Size Masters (`speed_master`/`size_master`).
- [04 WebMIDI](issues/04-webmidi-learn.md): `MidiManager`, Learn no menu de
  contexto e persistência por dispositivo.
- [05 Walk](issues/05-highlight-fixture-walk.md): Walk com ←/→, highlight e
  `fixture.set_invert` (override runtime).
- [06 Bootstrap](issues/06-auto-bootstrap.md): `console.bootstrap` idempotente
  (grupos, paletas e bancada).
- [07 EFX inline](issues/07-efx-inline-programmer.md): efeito no programmer e
  STORE como Collection (Scene + EFX).
- [08 Stage View](issues/08-stage-view-recipes.md): gaveta 2D, marquee e
  BLIND PREVIEW; receitas ficam como follow-up.
