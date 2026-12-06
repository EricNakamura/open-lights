# Bug: editor de matriz — escolher modo "UV" grava "Uv" e o engine cai em RGB

Type: implement
Status: done (26/nov/2026)
Blocked by: —

## Relatório — 26/nov/2026

- **Mudou**: o modo `uv` do editor envia `"UV"` (`controlModeName`); o resto segue capitalizado. Teste cobre o `rgbmatrix.set_option`.
- **Arquivos**: `ui/src/console/modals/MatrixEditor.tsx`, `ui/src/console/show.test.tsx`.
- **Verificação**: `npm --prefix ui test` → 80 verdes; `npx tsc -b` limpo.
- **Gotchas**: fix na UI (menor diff); o engine segue só aceitando `UV` maiúsculo.
- **Próximo**: —

## Repro (QA de interface, 26/nov/2026 — verificado no código)

1. Abrir o editor de matriz (menu da célula de uma RGBMatrix).
2. Trocar **Modo** para `uv`.
3. O select volta para `rgb` e a matriz segue em RGB.

## Causa

- A UI envia o valor capitalizado: `option("ControlMode", capitalize(mode))` → `"Uv"` (`ui/src/console/modals/MatrixEditor.tsx:104-112`, `:334-336`).
- O engine só reconhece `"UV"` (maiúsculo) e o resto cai em `Rgb`: `packages/engine/src/rgbmatrix.rs:245-254` (`Some("UV") => ControlMode::Uv`, `_ => ControlMode::Rgb`).

## Correção

- Mapear explicitamente (`uv` → `"UV"`; os demais capitalizados já coincidem: White/Amber/Dimmer/Shutter) e cobrir com teste de UI (ou mover a normalização para o engine aceitar case-insensitive — decidir).
- Conferir o mesmo para os outros selects do editor (RunOrder/BlendMode/Direction já batem com o parse: `Loop`/`PingPong`/`SingleShot`, `Normal`/`Mask`/`Additive`/`Subtractive`, `Forward`/`Backward`).

## Aceite

- Escolher `uv` → `rgbmatrix.state.control_mode` volta `uv`; teste de UI cobre.

Refs: `issues/26-editor-matriz-console.md`.
