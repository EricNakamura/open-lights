# Editor de matriz RGBMatrix no console

Type: implement
Status: done (26/nov/2026)
Blocked by: —

## Relatório — 26/nov/2026

- **Mudou**: menu da célula de matriz ganhou **"Editar matriz…"** — abre o editor como **modal do console** (decisão: o menu da célula é a casa das ações desde a issue 22; sem rota nova). Porte do editor clássico para Tailwind: Duração/FadeIn/FadeOut (segundos, commit no blur), Velocidade (×0,1), Modo/Ordem/Blend/Direção, cores (swatch + remover), propriedades do script e preview animado (canvas + slider de fase + Pausar/Animar).
- **Arquivos**: `ui/src/console/modals/MatrixEditor.tsx` (novo), `ui/src/console/SpeedInput.tsx` (extraído do drawer, reusado pelos dois), `ui/src/console/grid/PlaybackGrid.tsx` (item do menu), `ui/src/console/ShowScreen.tsx` (estado do modal), `ui/src/console/show.test.tsx`.
- **Verificação**: `npm --prefix ui test` → 65 verdes; `npx tsc -b` limpo. Comandos/host já existiam (`rgbmatrix.set_*`, `rgbmatrix.preview`); nada mudou no Rust.
- **Gotchas**: no jsdom o `getContext("2d")` é nulo — o desenho do canvas tem guard (o real anima a 120 ms só com o modal aberto).
- **Próximo**: issue 27 (DESK no SETUP técnico).

## Contexto

Veio da issue 22 (quarentena dos Editores clássicos): a célula de matriz no console só liga/desliga; a edição (opções, cores, propriedades e preview por fase) existia só na tela clássica. O protocolo já tem tudo: `query.rgbmatrix`, `rgbmatrix.state`, `rgbmatrix.set_property`, `rgbmatrix.set_color`, `rgbmatrix.set_speed_multiplier`, `rgbmatrix.set_option` e `rgbmatrix.map` (preview ARGB por fase).

## Escopo

- Decidir onde vive no console: modal pelo menu da célula? rota interna do console? drawer?
- Reaproveitar `ui/src/screens/Editors.tsx` (quarentena) como referência de campos e interações.

Refs: `issues/22-destino-telas-antigas.md`, `issues/05-e2b-programmer.md` (referência de rota interna).
