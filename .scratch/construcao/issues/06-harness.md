# F0.6 — Harness

Type: implement
Status: done
Blocked by: 02, 04, 05

## Escopo

Comparador + replay + golden de datagrama; adaptar a PoC `research/02-poc/`. Ref.: `research/02-oraculo-de-conformidade.md`, `SPEC.md` §Verificação.

## Notes

- **Comparador** (`apps/conformance`, lib + CLI `conformance diff`): contrato §4.3 codificado com 9 testes; **refinado com os dados do gate** (platôs/chegada exatos; início/meio com `max(1, ceil(LSB/ms × 15 ms))`) — registrado no `SPEC.md`.
- **`run` do CLI**: carrega `.qxw`, resolve defs (`--fixtures`), autostart de cena, N ticks a 20 ms, captura ArtDmx no formato da PoC (frame 0 inicial para o alinhamento).
- **Gate da F0 executado (v1)**: `oracle-static` — 250 frames, **delta 0**; cenário de fade por cena (`FadeIn="1000"`) — 150 comparados, **delta máximo 4 LSB** (o jitter real do oráculo), **0 divergências**. Evidências/comandos em `notes/gate-f0/README.md`; capturas em `notes/gate-f0/`.
- O `oracle-fade.qxw` do ticket 02 usa **Chaser** (fora do v1): o cenário com Chaser fica para o gate da F2.
- Smoke de socket real (UDP 127.0.0.1) em `packages/artnet`. Pendência registrada: golden do **datagrama cru** (o codec tem golden de bytes próprio).
