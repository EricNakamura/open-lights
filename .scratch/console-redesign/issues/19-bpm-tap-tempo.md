# BPM / tap tempo global

Type: implement
Status: needs-triage
Blocked by: —

## Contexto

O header da referência tem `BPM 128.4` e o drawer TEMPO tem os botões `128` (tap) e `C`. Hoje o único "tempo" é o tap por SpeedDial (`widget.speed_dial { action: tap }`). Placeholder na v1 (`issues/01`, `issues/07`).

## Escopo

- Relógio de batidas global no engine (tap tempo com média) + `beat` já existente no `Tick`.
- BPM alimenta: dials sem função (preset `Tap`?) e as durações em "Beats" das funções (o fork tem `tempoType == Beats` no `Scene::write`).
- Protocolo: `engine.set_bpm`/`engine.tap`, flag/valor no `state`; botão `C` = limpar BPM.
- UI: campo BPM editável no header, tap no drawer.

## Em aberto

- Semântica exata do beat no fork (o harness já usa `beat` no `Tick`?) — conferir `mastertimer`/`function` do fork (Beats + `incrementElapsedBeats`).
- O que "BPM global" faz num show sem funções em beats (só exibir?).

Refs: `crates/engine/src/clock.rs` (Tick.beat), `scene.rs` do fork (`tempoType`).
