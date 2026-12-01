# 08 — E8: Mini Stage View 2D + Receitas

Type: task
Status: done (Stage View; receitas parciais)

## Relatório — 01/dez/2026

- **Stage View 2D** colapsável no topo do SHOW (botão **Stage** ou tecla **V**):
  SVG com o palco, fixtures posicionadas pelo `<Monitor><FxItem>` (grid quando
  não há posição), halo = cor RGB × dimmer, vetor curto de Pan/Tilt e badge
  **BLIND PREVIEW** com o BLIND ligado.
- **Stream**: com a gaveta aberta o SHOW assina todos os universos a 25 Hz
  (`subscribe`); o store guarda `universeValues` por universo. Fechar cancela a
  assinatura.
- **Marquee**: arrastar uma caixa no SVG seleciona os fixtures e envia
  `programmer.select`.
- **Protocolo**: `FixtureInfo` ganhou `position` e `attributes` (atributo →
  canal MSB) para a UI calcular a cor sem novo evento.
- **Arquivos**: `ui/src/console/stage/StageView.tsx`,
  `ui/src/console/ShowScreen.tsx`, `ui/src/{protocol,store}.ts`,
  `crates/protocol/src/{schema,dispatch}.rs`, `crates/cli/src/lib.rs` (+ testes).
- **Verificação**: `cargo test --workspace` verde; UI 143.
- **Pendente (receitas)**: persistir `source_group_id`/`palette_ref`/
  `matricks_spec` nas cenas/EFX e `RebakeGroupRecipes { group_id }` quando o
  grupo muda. Fica como follow-up declarado.
- **Próximo**: validar no app real o BLIND com marquee e a cor/movimento no
  preview enquanto a saída Art-Net real fica congelada.
