# F0.6 — Harness

Type: implement
Status: open
Blocked by: 02, 04, 05

## Escopo

Comparador + replay + golden de datagrama; adaptar a PoC `research/02-poc/`. Ref.: `research/02-oraculo-de-conformidade.md`, `SPEC.md` §Verificação.

## Notes

- **Fatia adiantada**: comparador do contrato §4.3 pronto (`tools/conformance`: lib + CLI `conformance diff A.csv B.csv [--universe N] [--no-align]`), 8 testes sintéticos — platôs exatos, início/chegada de rampa no mesmo índice, tolerância `max(1, ceil(slope×10 ms))` no meio de rampa, gap de `seq` ⇒ inconclusivo, alinhamento pelo primeiro frame que muda.
- **Falta**: captura Rust (subcomando `run` do CLI), integração com a PoC C++ e golden do datagrama cru.
