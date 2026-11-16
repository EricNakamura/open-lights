# F0.3 — `.qxw`/`.qxf`

Type: implement
Status: claimed
Blocked by: 01

## Escopo

Loader/saver v1 com preservação opaca (R5) + testes R1/R3 + casos de canto do corpus. Ref.: `research/03-corpus-qxw.md` §4.

## Notes

- **Fatia A (feita)**: `xml.rs` (árvore com ordem preservada + escrita determinística — R1) e `fixture_def.rs` (`.qxf`: DTD/raiz e ≥1 modo obrigatórios, canal órfão preservado com filhos, creator/physical opacos); testdata = 3 `.qxf` reais do corpus; **11 testes verdes** (clock + xml + qxf).
- **Fatia B (pendente)**: `.qxw` — Workspace/Engine tipados (v1) + preservação opaca (R5) + teste com o `Legacy.qxw` real.
- R3 (paridade de avisos) fica para quando o loader tiver canal de avisos.
