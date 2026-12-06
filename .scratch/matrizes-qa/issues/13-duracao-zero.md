# 13 · Duração 0 roda sem renderizar nada (para sempre)

Type: task
Status: resolved
Severity: ergonomia
Effort: S

## Relato

`RgbMatrix::write` (`packages/engine/src/rgbmatrix.rs`) devolvia `true` quando a
duração efetiva era 0: a matriz ficava `running=true`, fase 0 e **nada** escrito
na saída, indefinidamente ("rodando mudo"). Medido no harness: `function.set_speed
{duration:0}` → `running` true, sum 0, fase 0 para sempre — sem erro.

## Answer

Resolvido em 06/dez/2026.

- Escolha mínima e segura: `write` usa
  `effective_duration(beat_ms).max(TICK_MS)` — Duração 0 vira **1 tick (20 ms)
  por passo**. O executor anda (SingleShot termina, o operador vê o efeito) em
  vez de ficar mudo; 0 continua aceito no editor e o template guarda 0.
- Cobre também `Beats` com BPM alto, onde a duração efetiva poderia arredondar
  para 0 (`duration × beat_ms / 1000`).
- Testes: `mastertimer::tests::zero_duration_matrix_advances_every_tick` e
  `zero_duration_matrix_advances_every_tick` no harness (fase > 0 no 1º tick e
  passo avança a cada tick).
- Alternativa descartada: recusar dur 0 no `function.set_speed`/`set_property` —
  quebraria o fluxo da UI (campo com `min=0`) sem ganho.
