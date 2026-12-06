# 12 · `edit::rgbmatrix_set_option(.., "BlendMode", ..)` grava filho que o motor ignora

Type: task
Status: resolved
Severity: ergonomia
Effort: S

## Relato

`rgbmatrix_set_option` (`packages/engine/src/edit.rs`) criava `<BlendMode>` como
**filho** do `<Function>`, mas `RgbMatrix::from_element` lê o **atributo**
(`rgbmatrix.rs`). O CLI contornava o problema escrevendo o atributo direto no
host, então o protocolo funcionava — qualquer outro chamador (teste, futura tela)
falhava em silêncio e o blend caía em `Normal` (foi o que aconteceu na primeira
rodada da auditoria: 4 blends → todos Normal).

## Answer

Resolvido em 06/dez/2026.

- `rgbmatrix_set_option` trata `BlendMode` como **atributo** (`set_attr`) e sai
  antes do caminho de filhos; o contorno duplicado no host foi removido (o
  `RgbMatrixSetOption` chama o `edit` direto).
- Teste de round-trip:
  `edit::tests::rgbmatrix_set_option_blend_mode_sets_attribute` grava
  `Subtractive`, garante que não existe filho `<BlendMode>` e que
  `RgbMatrix::from_element` lê `BlendMode::Subtractive`.
