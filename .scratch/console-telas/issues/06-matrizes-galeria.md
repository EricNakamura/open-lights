# 06 — Galeria de RGBMatrix no SETUP

Type: task
Status: resolved
Blocked by: —

## Relato (QA do Eric, 01/dez/2026)

> "me ajude dando ideia de como eu deveria implementar a tela para as rgbmatrix".

Hoje a matriz só tem o `MatrixEditor` (modal 640 px) aberto pelo menu da célula
— uma ficha técnica, não um instrumento. E o modelo real do engine é:

- a animação é gravada em `<Algorithm Type="RGBLua">` **na criação**
  (`packages/engine/src/edit.rs`); `rgbmatrix_set_property` só mexe em
  `<Property>`/`<Tempo>`;
- logo **matriz = (grupo × animação)** e "outra animação" é outra função — o
  wizard já cria uma por script por grupo (`apps/cli/src/lib.rs`).

## Proposta

Tela **SETUP › Funções › Matrizes** (decisão do Eric: criação só no SETUP; no
SHOW apenas se executa pela grade):

- **Grupos elegíveis** como chips (com geometria e RGB).
- **Galeria de animações** (scripts de `--scripts`) com busca e ✓ quando já
  existe matriz daquele grupo com aquele script.
- **Prévia** com `rgbmatrix.preview`/`rgbmatrix.map` (120 ms), play/pause e fase
  arrastável; parâmetros à direita (velocidade, BPM/Batidas, modo, ordem, blend,
  direção, cores 0–4, propriedades do script) — tudo já suportado por
  `rgbmatrix.*`.
- **Aplicar** = criar ou reusar a função `«Grupo · Script»` (idempotente), com
  ações explícitas "Rodar agora" e "Vincular célula NN" (`console.set_cell`).
- **Empty state** honesto quando não há scripts (mesmo texto do wizard).
- **Atalho**: F9 leva ao SETUP (issue 01) e, daqui, a tela abre direto em
  Matrizes.

## Protocolo (faltando)

- `rgbmatrix.create {name, group, script}` — `edit::rgbmatrix_create` já existe
  no engine, falta a ponta no schema/dispatch/README/UI.
- `query.rgbmatrix_scripts` → `rgbmatrix.scripts {scripts}` (o
  `scene_wizard.state` traz, mas é relatório pesado).
- `GroupInfo.matrix: bool` (o wizard calcula em `SceneWizardGroupInfo.matrix`;
  `size {x,y}` sozinho não diz se há RGB).

## Aceite

- Escolher grupo + animação, ver a prévia e criar a matriz vinculada à célula.
- Repetir a mesma escolha **não** duplica a função.
- Nenhuma criação de matriz no SHOW.

## Fora

- Trocar a animação in-place (`rgbmatrix.set_algorithm`) — ver "Not yet
  specified" do mapa; executores de matriz dedicados no SHOW.

## Answer

Implementada em `ui/src/setup/functions/MatrixGallery.tsx`, acessível por
SETUP › Funções › **Matrizes** (aba nova ao lado de Funções; F9 continua
alternando SHOW ⇄ SETUP).

- **Grupos elegíveis**: chips com geometria e RGB; `GroupInfo.matrix` agora é
  calculado pelo engine (`scene_wizard::accepts_matrix`), sem inferir por
  tamanho.
- **Galeria**: scripts de `--scripts` com busca e ✓/`existe` quando já há
  matriz daquele grupo com aquele script. Empty state com o mesmo texto do
  wizard.
- **Aplicar**: `rgbmatrix.create {name, group, script}` cria ou reusa a matriz
  do par (idempotente no host, comparando `<FixtureGroup>` e `<Algorithm>`).
  O evento `rgbmatrix.created` informa `created=false` quando reusou.
- **Prévia**: `rgbmatrix.preview`/`rgbmatrix.map` a 120 ms, play/pause e fase
  arrastável; parâmetros à direita (tempo BPM/Batidas, duração, velocidade,
  modo, ordem, blend, direção, cores 0–4 e propriedades do script).
- **Ações**: **Rodar agora** (`function.set_status`) e **Vincular célula NN**
  (`console.set_cell`, preferindo a página "Matrizes").
- **Protocolo**: `rgbmatrix.create`, `query.rgbmatrix_scripts` →
  `rgbmatrix.scripts {scripts, matrices}`, `rgbmatrix.created` e
  `GroupInfo.matrix` (README atualizado).

Limitação honesta: a matriz nova só ganha prévia depois de **Aplicar** — o
engine não renderiza script/parâmetros sem uma função criada (não há matriz
"rascunho" no protocolo). Para pares que já existem, a prévia abre na seleção.

Testes: dispatch (criar/reusar, grupo inválido/script vazio, consulta
read-only), host (create duas vezes sem duplicar + lista de matrizes) e UI
(acesso SETUP › Funções › Matrizes, elegibilidade, busca, ✓ existente,
criar/reusar, prévia/fase, Rodar/Vincular e empty state).
