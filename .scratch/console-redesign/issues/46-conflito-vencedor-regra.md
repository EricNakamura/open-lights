# Conflito DMX: o alerta nomeia o vencedor errado (regra da UI ≠ engine)

Type: implement
Status: needs-triage
Blocked by: —

## Achado (QA de interface, 26/nov/2026 — verificado)

- A UI define o vencedor do canal pelo **maior endereço** (`ui/src/lib/patch.ts:110-113`) e o alerta escreve "X sobrescreve Y" (`ui/src/setup/patch/ConflictAlert.tsx:28-35`).
- O engine dá o canal à **primeira fixture na ordem do arquivo**: `owners.contains_key` → `continue` ("a primária define o canal", `crates/engine/src/doc.rs:336-339`; mesma regra no `edit.rs:326-327`).

Quando a fixture de id menor está num endereço maior, o alerta inverte o vencedor — o operador "resolve" acreditando numa coisa e a saída segue outra.

## Escopo

- Fonte única da regra: decidir se a UI espelha o engine (primeira na ordem = dona) ou se o engine passa a dar o canal ao maior endereço (hoje o design sugere maior vence — conferir com o fork antes).
- Corrigir `lib/patch.ts`/`ConflictAlert` (ou engine) + teste com o caso invertido (id menor no endereço maior).

## Aceite

- Caso invertido: o alerta nomeia o mesmo vencedor que a saída DMX.
- Teste unitário do `overlaps` (ou do engine) cobrindo a ordem.

Refs: `issues/08-s3-setup-simples.md`, `crates/engine/src/doc.rs:336`, `research/01-referencia.md` (quadro 05: "Beam 7R 01 sobrescreve Par RGBW 04").
