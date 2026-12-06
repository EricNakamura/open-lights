# BPM / tap tempo global

Type: implement
Status: done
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

Refs: `packages/engine/src/clock.rs` (Tick.beat), `scene.rs` do fork (`tempoType`).

## Entrega (22/nov/2026)

- **Engine**: `MasterTimer::set_bpm`/`bpm()` ligam o gerador de batidas interno (`BeatClock` do `<BeatGenerator>`): BPM 0 desliga, >0 passa a bater a cada `60000/BPM` ms. O BPM aparece em `engine.state`/`state`.
- **Protocolo**: `engine.set_bpm { bpm }` → `engine.state` com `bpm`.
- **UI**: o chip BPM do header virou input numérico (0–300; vazio = —) e o TEMPO do drawer ganhou `TAP` (até 4 intervalos numa janela de 3 s) e `C` (limpa). `lib/tap.ts` com testes (120 BPM a 500 ms; média; janela).
- **Testes**: `tapBpm` (UI), `engine.set_bpm` no protocolo. QA real: input 120 → `query.state.bpm = 120`; C → 0. Rust 198 verdes; UI 56.
- **Nota**: o BPM é de sessão (não grava no `.qxw`; o `<BeatGenerator>` do arquivo permanece). As funções em Beats (cenas/chasers) passam a seguir a batida.
