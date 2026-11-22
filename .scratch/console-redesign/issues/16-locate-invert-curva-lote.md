# LOCATE/TESTAR, INV PAN/TILT, SWAP P/T, CURVA DIMMER e lote de modo

Type: implement
Status: needs-triage
Blocked by: —

## Contexto

A referência mostra no SETUP: `LOCATE ATIVO`, `TESTAR` por unidade, e na tabela técnica `INV PAN`, `INV TILT`, `SWAP P/T`, `CURVA DIMMER`, `TROCAR MODO DMX` (lote). Tudo desabilitado na v1 (`issues/08`, `issues/09`).

## Escopo

- **LOCATE/TESTAR**: acender a fixture (intensidade 100% + posição neutra quando tiver) como override temporário na prioridade mais alta (não mexe no programmer); toggle por fixture/grupo.
- **INV PAN / INV TILT / SWAP P/T**: flags por fixture gravadas no `.qxw` (verificar como o fork/QLC representa — provavelmente `<Invert>`/canal); aplicar em toda escrita de pan/tilt da fixture (inclui paletas e programmer).
- **CURVA DIMMER**: curva por fixture (Linear/…); porta as opções do fork (`Curve` no ChannelModifier?).
- **TROCAR MODO DMX em lote**: o mesmo `fixture.set_mode` da tabela, para N selecionadas (já existe a peça por linha).

## Em aberto

- Representação no `.qxw` do invert/swap no fork (confirmar antes de especificar); sem isso, flags de sessão só.
- Curvas do fork (lista exata) e onde aplicam (intensidade apenas?).

Refs: quadro 04/05 da referência; `editor/fixture properties` do fork.
