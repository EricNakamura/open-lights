# Drawer do programmer não mostra os valores staged (load de cena invisível)

Type: implement
Status: done (26/nov/2026)
Blocked by: —

## Relatório — 26/nov/2026

- **Mudou**: `programmer.state` ganhou `fixture_values` (valores semânticos por fixture selecionada: dimmer/RGBW + pan/tilt em graus, resolvidos no engine, com fallback para a base da origem — o UPDATE esvazia os staged); o drawer reflete nos controles, **uniforme pela seleção** (primeiro valor presente; sem nenhum, defaults). Mexer num controle segue aplicando a todos os selecionados.
- **Arquivos**: `packages/engine/src/programmer.rs` (struct + `value`/`origin_base`), `packages/engine/src/mastertimer.rs` (`programmer_fixture_values` + `position_degrees`), `packages/protocol/src/{schema,dispatch}.rs` + `README.md`, `ui/src/protocol.ts`, `ui/src/store.ts`, `ui/src/console/drawer/ProgrammerDrawer.tsx`, testes.
- **Verificação**: `cargo test --workspace` → engine 134, protocol 24 (demais inalterados); `npm --prefix ui test` → 81 verdes; `npx tsc -b` limpo.
- **Gotchas**: pan com LSB volta exato; tilt de 8 bits arredonda (135° → 134°); heads diferentes mostram o primeiro canal (aproximação). Decisão do Eric: controle uniforme pela seleção, sem ajuste individual.
- **Próximo**: verificação visual no app real (lista acumulada do HANDOFF).

## Relato (QA de interface, 26/nov/2026)

> "parece que os valores da cena não são carregados" — carregar a cena no programmer (menu da célula → `programmer.load_scene`) não muda nada visível no drawer além da lista SELECIONADOS e do chip "Editando «cena»".

## Causa (verificada no código)

- O engine **carrega sim**: `programmer_load_scene` copia os valores da cena para o staged, marca `origin` e a camada de override aplica na saída (`packages/engine/src/mastertimer.rs:460` e `:608`); o evento `programmer.state.values` vem preenchido.
- O drawer (`ui/src/console/drawer/ProgrammerDrawer.tsx:25-27`) usa `useState` local com defaults (dimmer 0, RGBW branco, pan 180/tilt 135) e **nunca lê** `state.programmer.values`. Nenhum componente renderiza os valores staged — só `values.length > 0` (`ui/src/console/ShowScreen.tsx:100`, para o "GRAVAR AQUI").
- O TEMPO também engana quando não há origem: o `SpeedInput` desabilitado mostra `0.0s` (default local, `ui/src/console/SpeedInput.tsx:18-21`) — valor falso apresentado como se fosse o da cena.
- A spec da issue 07 pedia os controles com valores ("pad com valores do programmer quando existirem", "sliders com valor"); a entrega ficou com estado local. Os comentários do topo do drawer ("pan/tilt read-only até a 21", "tempo read-only até a 19") estão vencidos — o código já escreve nos dois.

## Decisão de contrato (o que destrava)

O front não consegue mapear `(fixture, channel, value)` → widget: `FixtureInfo` não traz os índices dos canais (`ui/src/protocol.ts:61-70`). Opções:

1. **Engine emite valores semânticos por fixture** (espelho dos setters: dimmer 0-255, RGBW, pan/tilt em graus) — sem mudar `FixtureInfo`.
2. Protocolo ganha o mapa de canais da def (grupo/cor → índice) e a UI mapeia o cru.

## Em aberto

- Depois do UPDATE, `Programmer::commit` esvazia os staged (`packages/engine/src/programmer.rs:118-125`) — o que o drawer mostra? (Numa mesa os valores permanecem no programmer; decidir se o engine mantém ou se o estado semântico inclui a base da origem.)
- DIMMER/COLOR/PAN-TILT devem seguir a seleção (trocar a seleção re-sincroniza) e o load de outra cena.

## Aceite

- Após `load_scene`, o drawer mostra os valores da cena (quadro 02: dimmer 224, RGBW 255/122/46/0, pan/tilt 128/096); mexer num controle atualiza só o que mudou; CLEAR volta aos defaults.
- Testes de UI (mock) + teste de engine/protocolo se a decisão for a opção 1.

Refs: quadro 02 (`research/01-referencia.md`), `issues/07-s2-show-edit-blind.md`, `issues/13-update-store-celula-ocupada.md`.
