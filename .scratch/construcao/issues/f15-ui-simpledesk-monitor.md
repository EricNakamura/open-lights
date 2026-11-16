# F1.5 — UI: Simple Desk e Monitor básicos

Type: implement
Status: done
Blocked by: F1.4

## Escopo

Simple Desk: override por canal (prioridade máxima, “solta” canal/universo).
Monitor: valores DMX (pós-GM) ao vivo. Ref.: inventário 04.

## Notes

- **Engine**: Simple Desk como DMXSource (`simple_desk_tick` em `run_sources`),
  fader `SimpleDesk` por universo, canal com flag `Override`
  (`simpledeskengine.cpp:286,378-388`); `simpledesk.set_channel/reset {universe, channel?}`;
  reset do universo restaura defaults e dispensa o fader. Testes: override vence
  cena, reset devolve o canal, Design/Operate não gateia o Simple Desk.
- **Monitor**: `query.channels {universe, from, count}` + stream `channels.values`
  (25 Hz default) só para universos assinados (`subscribe` no transporte, união
  por conexão; observadores podem consultar — fix do smoke).
- **UI**: `SimpleDesk.tsx` (bancos de 64 canais, sliders, reset por canal e do
  universo) e `Monitor.tsx` (grade 16×512 com cores por faixa). Ambos assinam o
  universo corrente.
- **Verificado**: smoke `notes/f14/smoke-serve.mjs` (CH 16=200 aparece no stream)
  + testes de render com o layout real do corpus (`ui/src/screens/screens.test.tsx`).
