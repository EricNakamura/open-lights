# LOCATE/TESTAR (patch)

Type: implement
Status: done
Blocked by: —

## Contexto

A referência mostra no SETUP: `LOCATE ATIVO`, `TESTAR` por unidade, e na tabela técnica `INV PAN`, `INV TILT`, `SWAP P/T`, `CURVA DIMMER`, `TROCAR MODO DMX` (lote). Tudo desabilitado na v1 (`issues/08`, `issues/09`).

## Escopo

- **LOCATE/TESTAR**: camada de teste por cima de tudo (ver entrega). O restante do
escopo original (INV/SWAP/CURVA e troca de modo em lote) foi separado para a
issue 23 — no fork essas flags vêm de *channel modifiers* da definição, não do patch.

## Escopo original (histórico)

- **LOCATE/TESTAR**: acender a fixture (intensidade 100% + posição neutra quando tiver) como override temporário na prioridade mais alta (não mexe no programmer); toggle por fixture/grupo.
- **INV PAN / INV TILT / SWAP P/T**: flags por fixture gravadas no `.qxw` (verificar como o fork/QLC representa — provavelmente `<Invert>`/canal); aplicar em toda escrita de pan/tilt da fixture (inclui paletas e programmer).
- **CURVA DIMMER**: curva por fixture (Linear/…); porta as opções do fork (`Curve` no ChannelModifier?).
- **TROCAR MODO DMX em lote**: o mesmo `fixture.set_mode` da tabela, para N selecionadas (já existe a peça por linha).

## Em aberto

- Representação no `.qxw` do invert/swap no fork (confirmar antes de especificar); sem isso, flags de sessão só.
- Curvas do fork (lista exata) e onde aplicam (intensidade apenas?).

Refs: quadro 04/05 da referência; `editor/fixture properties` do fork.

## Entrega (22/nov/2026) — LOCATE/TESTAR

- **Engine**: `FaderPriority::Locate` (extensão, acima de SimpleDesk) + `MasterTimer::set_locate`/`locate_fixtures`; fader por universo com os dimmers (master + heads) das fixtures testadas a 255. O estado é de sessão (não vai para o `.qxw`).
- **Protocolo**: `fixture.locate {fixtures, on}` → `locate.state {fixtures}`; `query.locate` (read-only) no welcome.
- **UI**: `LOCATE ATIVO` por card (toggle; aceso quando todas as unidades do card estão em locate) e `TESTAR` por unidade (momentâneo no press/release) no SETUP simples; `LOCATE` por linha na tabela técnica. Estado vem do `locate.state`.
- **Testes**: engine (locate vence cena, programmer e desk; off devolve; fixture inválida = erro), protocolo (`locate.state`/`query.locate`/erro) e UI (card + unidade). QA no fio: ch0 = 255 durante o locate e 0 ao desligar; TESTAR 255→0. Rust 196 verdes; UI 53.
