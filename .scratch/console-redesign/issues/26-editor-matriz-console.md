# Editor de matriz RGBMatrix no console

Type: implement
Status: needs-triage
Blocked by: —

## Contexto

Veio da issue 22 (quarentena dos Editores clássicos): a célula de matriz no console só liga/desliga; a edição (opções, cores, propriedades e preview por fase) existia só na tela clássica. O protocolo já tem tudo: `query.rgbmatrix`, `rgbmatrix.state`, `rgbmatrix.set_property`, `rgbmatrix.set_color`, `rgbmatrix.set_speed_multiplier`, `rgbmatrix.set_option` e `rgbmatrix.map` (preview ARGB por fase).

## Escopo

- Decidir onde vive no console: modal pelo menu da célula? rota interna do console? drawer?
- Reaproveitar `ui/src/screens/Editors.tsx` (quarentena) como referência de campos e interações.

Refs: `issues/22-destino-telas-antigas.md`, `issues/05-e2b-programmer.md` (referência de rota interna).
