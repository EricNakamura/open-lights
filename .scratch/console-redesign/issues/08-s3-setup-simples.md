# S3 · SETUP · SIMPLES (library, cards, DIP, régua, conflito)

Type: implement
Status: done
Blocked by: 01, 02

## Escopo

O quadro 04: header do SETUP, Library, APARELHOS PATCHADOS com cards agrupados + guia de endereçamento + painel DIP switch, régua do universo com blocos/ocupação/legenda e o alerta de conflito com resolução automática.

## Notes

- **Header**: `← VOLTAR AO SHOW` (verde → rota show), chip `SHOW | <nome do projeto>` (basename de `state.projectPath`), toggle `SIMPLES` (ativo claro)/`TÉCNICO`, `● SAÍDAS DMX / REDE` (verde, abre o modal da issue 09) + `SEM SAÍDA` quando aplicável (issue 18).
- **Library** (320px, `setup/Library.tsx`):
  - Busca client-side (filtra biblioteca + genéricos).
  - Dropzone `+ IMPORTAR .GDTF / .QXF` **desabilitado** com title `TODO issue 17`.
  - `GENÉRICOS RÁPIDOS 6`: lista fixa do design (Par LED RGB 3ch, Par LED RGBW 4ch, Par LED RGBW 7ch, Dimmer/Fresnel 1ch, Máquina de Fumaça 1ch, Strobo 2ch) filtrada por `fixture_defs` disponíveis (match por nome/modelo; sem match → esconder ou desabilitar, documentar); `+` abre o popover da issue 09 já com a def.
  - `BIBLIOTECA DO SHOW N`: `state.fixtures` agrupadas por (fabricante, modelo, modo) — nome, fabricante, badge `N ch`, `+`.
- **Cards patchados** (`setup/patch/`): agrupar fixtures por (modelo, modo, faixa contígua de endereços no mesmo universo) → card com badge `Nx`, nome, chips `Grupo: X` (via `groups.list` da 02 — fixture pertence ao grupo que a contém), `Univ u • Canais aaa–bbb`; ações `LOCATE ATIVO` (desabilitado, issue 16), `DIP SWITCH` (âmbar; expande), `AJUSTAR ▲/▼` (expande/colapsa o card). Card expandido mostra a `GUIA DE ENDEREÇAMENTO FÍSICO`: um sub-card por unidade (`#n`, `Visor: A<endereço padded 3>`, `TESTAR` desabilitado → 16) e, para a unidade selecionada, o painel `DIP SWITCH · UNIDADE #n`: 10 chaves verticais (1–9 = bits do endereço, 10 = modo), hint `dip 1–9 = endereço binário · dip 10 = modo`, texto `<Aaddr> = DIP k ON` (menor bit ligado; A001 → DIP 1).
- **Helpers puros** (`ui/src/lib/`): `dip.ts` (`dipOn(address) -> Set<1..9>`, `lowestOnDip`, formatação `A001`), `patch.ts` (`blocks(fixtures)`, `overlaps(blocks)`, `nextFreeAddress(fixtures, universe, channels)`, `occupancy(fixtures, universe)`), `kinds.ts` (cor por kind de função — compartilhado com a 03).
- **Régua** (`setup/patch/UniverseRuler.tsx`): tabs `UNIVERSO n` (de `state.universes`) + `+ NOVO UNIVERSO` desabilitado (title TODO — engine v1 é 1–2 fixos); `CANAIS USADOS: N / 512 (M LIVRES)`; zoom `– 100% +` (escala horizontal visual apenas); ticks `001..512` a cada 32; blocos por card com label + tags (`Haze`, `2x Strobo` como no design quando aplicável — rótulo = resumo do card) e cores determinísticas (verde/amarelo/azul/cinza por índice, legenda `Grupo · faixa`).
- **Conflito** (`ConflictAlert.tsx`): sobreposição = interseção de faixas de endereços no mesmo universo (helper `overlaps`); seção vermelha: `CONFLITO DMX DETECTADO NOS CANAIS aaa–bbb.` + `X sobrescreve Y.` + `RESOLVER AUTOMATICAMENTE` → reendereça sequencial (loop `fixture.set_patch { id, universe, address }` na ordem atual, a partir do primeiro endereço) + `query.fixtures`; blocos em conflito ganham contorno vermelho na régua; ocupação ganha `· N CONFLITO(S)`.

## Critérios

- Testes: `dip` (A001 → DIP 1; endereços de borda 512), `patch` (blocos, próximo livre, sobreposição), smoke do SETUP, resolver emite a sequência de `set_patch` esperada.
- Comparação visual com o quadro 04 (cards, DIP, régua, legenda, alerta).

## Entrega (22/nov/2026)

- `SetupScreen` (SIMPLES) + `SetupHeader` (VOLTAR AO SHOW, chip SHOW/projeto, toggle SIMPLES/TÉCNICO, SAÍDAS verde), `Library` (busca, dropzone desabilitado → 17, GENÉRICOS filtrados por `fixture_defs`, BIBLIOTECA DO SHOW), `PatchArea`/`FixtureCard` (cards agrupados, guia de unidades, DIP 1–10, TERAR/LOCATE desabilitados → 16), `UniverseRuler` (tabs, ocupação, zoom, ticks 001–512, blocos coloridos por grupo, legenda) e `ConflictAlert` + `RESOLVER AUTOMATICAMENTE`.
- **Helpers puros** `lib/dip.ts` (endereço→bits, `A001`, menor DIP) e `lib/patch.ts` (cards, grupo do card, ocupação, próximo livre, conflitos por par, resequence, cores por índice) com testes.
- **Convenção**: tela 1-based (`A001`, `UNIVERSO 1`), engine 0-based — `SetupScreen` soma/subtrai nas bordas. Endereço 512 não cabe nos dips 1–9 (mostra `DIP 1–9 OFF`); o card inicial expandido é o primeiro.
- Desabilitados com TODO: importar (17), `+` da Library (09 — o popover chegou no S4), LOCATE/TESTAR (16), `+ NOVO UNIVERSO`. Testes `setup.test.tsx` + helpers.
