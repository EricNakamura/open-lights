# Telas do console — espaço, palco, pools, efeitos e matrizes

## Destination

Devolver altura à grade do SHOW (o chrome fixo chega a ~736 px de 1040), tornar
o Stage View um instrumento de show (sobreposição flutuante) e dar às funções
(EFX, cue list, RGBMatrix) uma casa de operação: **editor em painel, execução na
grade**. A galeria de RGBMatrix entra no SETUP; no SHOW só se executa.

## Notes

- UI em `ui/src/console` (SHOW) e `ui/src/setup` (SETUP); Tailwind v4 com os
  tokens do `@theme` (`ui/src/styles.css`) — **sem CSS novo por classe**.
- Contrato UI↔engine em `packages/protocol/README.md`: comando novo passa por
  `schema.rs` → `dispatch.rs` → host (`apps/cli`) → `ui/src/protocol.ts` →
  `store.ts`, e o teste `readme_documents_every_command_and_event` cobra a doc.
- Copy em pt-BR; nada de tela clássica (issue 22 do `console-redesign`).
- Skill `console-ui` vale para todas as fatias; gates de UI: `npm --prefix ui test`
  e `npx tsc -b` (em `ui/`).

## Decisions so far (Eric, 01/dez/2026)

- **Stage = PiP, não gaveta**: flutua sobre a grade, **fechado por padrão**, e
  lembra aberto/tamanho/posição **por modo** (live/edit).
- **Clique no palco não limpa a seleção**: clique num aparelho seleciona
  (Shift/Cmd soma ou tira); clique no vazio é inerte; Cmd/Ctrl no vazio limpa.
- **F9 alterna SHOW ⇄ SETUP** (F1–F8 já são Flash dos faders).
- **Matrizes só no SETUP** (galeria grupo × animação); no SHOW só se executa,
  para o busk não encher o show de funções.
- **Editor de função = painel lateral; modal só para decisão curta** (renomear,
  apagar, vincular, MIDI learn, wizard). Vale para EFX, cue list e matriz.
- A sobreposição do palco é medida em px (viewBox == caixa), então a escala é
  uniforme e os círculos não viram elipses.
- **01 resolvida**: barra única (PALCO no fim da BuskBar), bancada LIVE 300 e
  F9 SHOW⇄SETUP. Fixo do LIVE ≈ 425 px.
- **02 resolvida**: `StagePanel` (PiP `absolute z-20` sobre a grade) +
  `StageView` medindo a própria caixa; clique no vazio é inerte, clique no
  aparelho seleciona, memória por modo e assinatura a 15 Hz.
- **03 resolvida**: GRUPOS com `max-h` + scroll, chips por família de tipo,
  swatch 40 px com nome e anel nos pretos, anel `select` na última paleta
  aplicada, `PALETTE_MIME` (fader = cena nova vinculada; célula vazia = cena no
  slot) e `+` das paletas como menu (Nova… / Capturar…), sem Dimmer 0.
- **04 resolvida**: EFX em painel lateral (400 px) com nome/Rodar-Parar/tempo,
  trajetória (`query.efx_preview` → `efx.trail`), geometria em %/graus, membros
  com nome legível e direção/offset inline (`efx.set_member`), **+ Seleção**
  (`efx.add_selection`) e copy pt-BR.
- **05 resolvida**: cue list em painel lateral (400 px) com transporte
  ⏮ ⏭ ⏹ GO e **lead real** (`chaser.goto` novo, `chaser.state.lead`, consulta a
  4 Hz enquanto roda); passos com barra proporcional, arraste pela alça
  (`chaser.move_step`), drop de cena sobre o passo substitui
  (`chaser.set_step`) e nos vãos insere; **+ Capturar do programmer** =
  `programmer.store` + `chaser.add_step` (a cena nova vem do `functions.list`);
  Duração/Hold em batidas mostram a duração efetiva (`× 60000/BPM`); "Avançado"
  colapsável; paleta de cenas no rodapé.
- **07 fase 1 resolvida**: seletor Páginas/Faixas na grade; em Faixas, 3
  linhas = 3 páginas (11 células cada), menu por linha, ‹/› desloca a janela e
  STORE/mover/vincular usam a página da linha. Visão em `localStorage` por
  projeto.
- **06 resolvida**: SETUP › Funções ganhou a aba **Matrizes** — chips de grupos
  elegíveis (`GroupInfo.matrix` vindo do engine, geometria + RGB), galeria de
  scripts com busca e ✓ quando o par grupo × script já existe, prévia a 120 ms
  com play/pause/fase e parâmetros à direita (`rgbmatrix.*`). **Aplicar** é
  idempotente (`rgbmatrix.create` reusa a matriz do par; `rgbmatrix.created`
  diz se criou), com **Rodar agora** e **Vincular célula NN**
  (`console.set_cell`, prefere a página "Matrizes"). A prévia de um par novo só
  aparece depois de aplicar: o engine não renderiza script sem função criada.
- **DnD nativo (correção pós-#03)**: o Tauri precisa de
  `.disable_drag_drop_handler()` (o handler dele engole o `dragstart` interno) e
  a caixa de seleção do `PlaybackGrid` não pode cancelar/capturar o
  `pointermove` de um gesto que começa em célula arrastável. O `draggable` do
  HTML basta (WebKit → `-webkit-user-drag: element`). Detalhes na skill
  `console-ui` > Drag-and-drop.

## Resolvidas

- [01 Orçamento do SHOW](issues/01-orcamento-show.md) — barra única, bancada
  300, F9.
- [02 Stage como PiP](issues/02-stage-pip.md) — sobreposição, clique seguro,
  CMY, 15 Hz.
- [03 Pools](issues/03-pools.md) — orçamento por seção, tipos, estado ativo.
- [04 EFX em painel](issues/04-efx-painel.md) — nomes, %/graus, membros
  editáveis, trajetória.
- [05 Cue list em painel](issues/05-cue-list-painel.md) — GO/lead real,
  timeline, arraste/replace e captura do programmer.
- [07 Faixas no playback](issues/07-faixas-playback.md) — fase 1 (linha por
  página); fase 2 em "Not yet specified".
- [06 Galeria de matrizes](issues/06-matrizes-galeria.md) — grupo × animação,
  `rgbmatrix.create` idempotente, prévia e vínculo à célula.

## Abertas

- (nenhuma — #01–#07 fechadas; fase 2 das faixas em "Not yet specified")

## Not yet specified

- **Fase 2 das faixas**: linha por grupo / pool pela seleção — precisa do engine
  expor os grupos que cada função toca (`functions.list.groups`).
- Trocar a animação de uma matriz existente: o `<Algorithm>` é gravado na
  criação (`packages/engine/src/edit.rs`) — precisa de `rgbmatrix.set_algorithm`
  + recarga, ou fica de fora de vez.
- Trajetória real do EFX no editor (`efx.trail`).
- Mover fixture no palco (`fixture.set_position`, `<Monitor><FxItem>`).
- Vetor de Pan/Tilt com 16 bits (`*Fine`) e `PanMax`/`TiltMax` (hoje 8 bits).
- Conferir a convenção do `<Monitor>`: o `StageView` divide a posição por 1000
  desde o E8.

## Comments

- 01 `open` — orçamento medido; correção = toolbar única (PALCO na BuskBar),
  bancada LIVE 300, F9 SHOW⇄SETUP.
- 02 `open` — `StagePanel` (novo) + `StageView` reescrito; risco de show
  (clique limpava a seleção) e distorção do desenho resolvidos no desenho.
- 03 `open` — as CORES somem da tela com muitos grupos; tipo de paleta
  indistinguível em "Posições & Efeitos"; `+` cria paleta Dimmer 0.
- 04 `open` — modal cobre o palco; lista de membros fala em IDs; rótulos em
  inglês.
- 05 `open` — não dá para tocar a cue list no editor; captura do programmer
  exige criar cena antes.
- 06 resolvida — matriz = (grupo × script); a galeria no SETUP cria/reusa o
  par. A prévia de um par novo exige Aplicar antes (sem rascunho no engine).
