# 11 · SpeedDial da VC morto (id da função gravado como texto)

Type: task
Status: resolved
Severity: critico
Effort: S

## Relato

Todo `SpeedDial` da Virtual Console perdia a ligação com a função:
`packages/engine/src/vc.rs::parse_speed_dial` exigia `<Function ID="…">`, mas o
fork/QLC+ grava o id como **texto** — `<Function FadeIn="0" FadeOut="0"
Duration="6">4</Function>` (`Legacy.qxw:498`). `function.attr("ID")` devolvia
`None` e o membro era descartado; os dials 9/20/23 do corpus ficavam com
`functions=[]` e girar não fazia nada (o "modificador de velocidade" clássico da
VC). Bias/slider usam atributo — por isso só o SpeedDial estava quebrado.

Evidência (engine.md, B1): `vc_speeddial_set_value(9, 409)` na matriz 4 rodando
não mudava a fase (Δ 0,220049 antes e depois).

## Answer

Resolvido em 06/dez/2026.

- `parse_speed_dial` aceita as duas formas:
  `attr("ID").and_then(parse).or_else(|| text().trim().parse())`.
- Testes: `mastertimer::tests::speed_dial_binds_function_by_text_and_legacy`
  (formato texto + os dials 9/20/23 do `Legacy.qxw` com 1 função) e
  `speed_dial_scales_running_matrix` (818 → 409 ms dobra o Δ da fase no run);
  harness `speed_dial_binds_by_text_and_scales_the_matrix`.
- A VC segue em quarentena no app; o parser já está certo para quando voltar.
