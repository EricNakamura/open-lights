# 03 — Pools: orçamento por seção, tipos e estado ativo

Type: task
Status: resolved
Blocked by: —

## Relato (QA do Eric, 01/dez/2026)

`ui/src/console/pools/Pools.tsx` (coluna de 280 px fixos):

- **[ERGONOMIA]** GRUPOS cresce sem limite (2 colunas × `h-8`) e empurra CORES
  para fora da tela: com 12 grupos o operador rola para achar a cor.
- **[ERGONOMIA]** "POSIÇÕES & EFEITOS" agrupa `type !== "Color"` num saco de
  gatos e mostra só `name || type` — "Frente" (posição) e "Full" (dimmer) ficam
  indistinguíveis.
- **[SUGESTÃO]** Cores de 36 px sem rótulo; preto sobre `#1b1e24` some no escuro.
- **[ERGONOMIA]** Aplicar paleta não deixa estado visual; nada indica a última
  aplicada.
- **[RISCO]** O `+` de "Posições & Efeitos" cria paleta **Dimmer com valor 0**.
- **[MA3]** Paleta não arrasta para fader (só grupo arrasta, `GROUP_MIME`).

## Proposta

1. **Orçamento por seção**: GRUPOS com `max-h` (~4 linhas) e scroll interno —
   CORES e POSIÇÕES ficam sempre na mesma posição vertical (memória muscular).
2. **Chips de tipo** acima da seção de paletas (POSIÇÕES · BEAM · DIM · GOB ·
   SHT · FOC), agrupando por `palette.type`; nome + badge quando ambíguo.
3. **Swatch 40 px com nome embaixo**; anel interno claro para pretos; badge de
   MIDI aprendido e da tecla (quando houver).
4. **Estado ativo**: a paleta que originou os valores da seleção fica com anel
   `--color-select`; some quando o programmer é limpo.
5. **Arrastar paleta** para fader/célula (novo MIME, reaproveitando o
   `dropOn` da `Bank`).
6. `+` vira **menu**: "Novo grupo…" / "Capturar do programmer…" (nada de Dimmer 0).
7. Opcional: alça de largura (240–360 px) e modo compacto (só nomes).

## Aceite

- Com 20 grupos, CORES continua visível no mesmo lugar.
- Estados e filtros legíveis no escuro (contraste dos swatches).
- Nenhuma paleta criada por engano.

## Fora

- Editar paleta no lugar (segue no modal `PaletteForm`); reordenar seções.

## Answer

Implementado em 01/dez/2026.

- **Orçamento**: o grid de GRUPOS virou um container com `max-h-[158px]`
  (~4 linhas) e scroll interno (`role="group"`, `aria-label="Grupos do show"`);
  CORES e POSIÇÕES ficam sempre na mesma posição vertical.
- **Chips por tipo**: acima da lista de POSIÇÕES & EFEITOS, um chip por família
  de `palette.type` (POSIÇÕES/DIM/GOB/SHT/ZOOM/…) + TODAS; clicar filtra,
  clicar de novo volta para TODAS. Em TODAS, cada linha mostra o badge do tipo
  (nome + badge quando ambíguo).
- **Swatch 40 px com nome embaixo** (grid de 5 colunas), anel interno claro nos
  pretos (`isDark` por luminância) e badge **M** quando a paleta tem MIDI
  aprendido (`MidiManager.version` + `useSyncExternalStore`).
- **Estado ativo**: a última paleta aplicada fica com `aria-pressed` e anel
  `--color-select`; some quando o programmer esvazia ou a seleção muda. É um
  rastreio da UI (o engine ainda não expõe a origem da paleta — follow-up da
  issue 21).
- **Arrastar paleta**: novo `PALETTE_MIME`; no fader (`Bank.dropOn`) aplica no
  programmer e grava como cena nova vinculada (`console.store_to_fader`
  `create_new`); na célula vazia (`EmptyCell`) aplica e grava a cena no slot
  (`programmer.store`), com realce "Soltar paleta".
- **`+` das paletas virou menu**: "Nova cor…/Nova paleta…" (tipo do `.qxw`
  escolhido no formulário, valor vazio → Salvar desabilitado; nada de Dimmer 0)
  e "Capturar do programmer…" (feature group). O `+` de GRUPOS segue direto
  para a nomeação.
- Fora: alça de largura/compacto (opcional) e badge de tecla (não há mapa
  paleta→tecla).

Arquivos: `ui/src/console/pools/Pools.tsx`, `ui/src/console/SectionHead.tsx`,
`ui/src/console/grid/drag.ts`, `ui/src/console/grid/PlaybackGrid.tsx`,
`ui/src/console/bank/Bank.tsx`, `ui/src/console/midi/MidiManager.ts`,
`ui/src/console/ShowScreen.tsx`, `ui/src/console/show.test.tsx`.

Testes: `npm --prefix ui test` → 155 (7 novos); `npx tsc -b` limpo; build ok.
