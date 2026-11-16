# F0.3 — `.qxw`/`.qxf`

Type: implement
Status: done
Blocked by: 01

## Escopo

Loader/saver v1 com preservação opaca (R5) + testes R1/R3 + casos de canto do corpus. Ref.: `research/03-corpus-qxw.md` §4.

## Notes

- **Fatia A**: `xml.rs` (árvore com ordem preservada + escrita determinística — R1) e `fixture_def.rs` (`.qxf`: DTD/raiz e ≥1 modo obrigatórios, canal órfão preservado, creator/physical opacos); testdata com os 3 `.qxf` reais.
- **Fatia B**: `workspace.rs` — Workspace/Engine tipados (fixtures com ids furados preservados `[0..6, 8, 9]`, funções por tipo, VC/SimpleDesk/Monitor/Palette/grupos opacos), legado direto sob Workspace migra pro Engine (como o fork), desconhecidos são descartados (como o fork); testdata com os 3 `.qxw` reais (Legacy, test-patch, autosave).
- **18 testes verdes** (clock + xml + qxf + qxw), incluindo segunda-escrita byte-estável nos 3 `.qxw` reais e nos 3 `.qxf`.
- R3 (paridade de avisos) fica para quando o loader tiver canal de avisos.
