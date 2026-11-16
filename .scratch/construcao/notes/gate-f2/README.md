# Gate da F2 — editores (round-trip + DMX)

> 2026-11-16 · harness: `serve` (edição pelo protocolo) + `conformance` + captura da PoC.

## Ideia

O plano pede *"gate por editor no harness quando aplicável (dump/edição via
round-trip + DMX)"*. Aqui o ciclo completo: **editar pelo protocolo → salvar →
derivar o cenário → os dois engines carregam o arquivo editado → DMX idêntico**.

## Roteiro

`edit-driver.mjs` (via `serve`):

1. `scene.create` "Gate F2" → cena nova;
2. `scene.set_value` nos dimmers das 8 mini-LEDs com valores distintos
   (`10, 40, 90, 130, 170, 210, 240, 255`) — um por fixture;
3. `function.set_speed` `FadeIn=1000` (as rampas entram no diff);
4. `simpledesk.set_channel` 77 e `dmxdump.to_scene` (não-zero) → cena "Gate F2 Dump";
5. `engine.save_project`.

`derive.py` monta o cenário do harness a partir do **arquivo salvo pelo engine**
(autostart = cena 21, patch Art-Net para 127.0.0.1) e os dois engines rodam:

```bash
./run-gate.sh
```

## Veredito: **PASSOU**

```
universo 0 · frames A=224 B=201 · alinhamento 2 / 1
comparados 200 · delta máximo 4 · divergências 0
```

Mesmo contrato do gate-f0: rampas de 1 s toleradas (o dt medido do fork), platôs
exatos. O arquivo saiu do editor (não de um `.qxw` escrito à mão), então o gate
cobre: criação/valores/velocidade de cena, dump de DMX e o round-trip do save.

## Limites

- O editor da UI (React) é coberto pelos testes de render + comandos; o gate
  aqui é do **caminho engine+protocolo** (é ele que o harness pode replayar).
- Edição de VC/patch não entram neste gate (cobertas por testes de engine e
  smoke); quando doer, um cenário com `vc.set_geometry` + captura fecha o ciclo.
