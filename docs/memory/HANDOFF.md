# Handoff

> Retrato vivo do **repo inteiro**. Não substitui o `map.md` por esforço em `.scratch/<esforço>/`.
> Atualize ao fechar uma etapa; mantenha objetivo e atual — histórico antigo vai pro Git.

## Estado atual

- Engine Rust + Art-Net + `.qxw` + UI React em shell Tauri: **F0–F2 fechadas**, **F3 em andamento** (chaser/cue list/EFX — ver `docs/plano-de-construcao.md`).
- UI segue o **redesenho do console** (SHOW/SETUP + programmer); mapa e decisões em `.scratch/console-redesign/map.md`. **Sem interface legada no app**: as telas clássicas (VC/Simple Desk/Monitor/Editores) estão em quarentena (issue 22) — fora do app, código e testes preservados; os **ContextMenus foram removidos** com o `react-contexify` (issue 28) e os menus de contexto seguem a lib local `ui/packages/context-menu/` (issue 29), com a definição por tela em `ui/src/console/menus/`.
- Contrato UI↔engine (todos os comandos/eventos) em `crates/protocol/README.md`; o teste `schema::tests::readme_documents_every_command_and_event` cobra a documentação.
- Rodar: `./openlights` (build + app) · gates de conformidade em `.scratch/construcao/notes/gate-*/run-gate.sh`.

## Feito nesta sessão

- Commits do trabalho pendente da sessão anterior (protocolo de sessão + skills; issue 13 parte STORE) — a árvore estava suja.
- **Issue 13 fechada (UPDATE)**: carregar a cena no programmer (menu de contexto da célula → `programmer.load_scene`) e `programmer.update` gravando **só os canais alterados** desde o load; `programmer.state` ganhou `origin`; STORE/UPDATE reemitem o estado do programmer. Decisões com o Eric; origem paleta movida para a issue 21. Testes: engine 126, protocol 24, cli 10, UI 63; QA WS real (load → set → update → save → reload).
- **Issue 22 fechada (corte do legado)**: rota dos Editores (F2) removida do app; `App`/`ConsoleApp`/`ShowScreen`/`PlaybackGrid` sem `onEditFunction`; `query.widgets` saiu do boot; menu da célula ganhou **Renomear…** (inline) e **Apagar** (confirmação em 2 toques — `prompt`/`confirm` não existem no WebView2). Telas clássicas em **quarentena**. Lacunas viraram issues 25 (velocidades da cena), 26 (editor de matriz), 27 (DESK no SETUP técnico). Grafo derivado inalterado (sem nova fronteira de crate/módulo).
- **Issue 25 fechada (TEMPO do drawer)**: FADE/DELAY editam a cena carregada no programmer (origem do UPDATE) via `function.set_speed`, commit no blur/Enter; FADE = FadeIn, DELAY = FadeOut (assumido: o engine não tem delay). Testes: UI 64, tsc limpo.
- **Issue 26 fechada (editor de matriz)**: "Editar matriz…" no menu da célula abre o editor em **modal do console** (tempos em segundos, velocidade, modo/ordem/blend/direção, cores, propriedades, preview animado a 120 ms). `SpeedInput` extraído para `ui/src/console/SpeedInput.tsx` e reusado pelo drawer e pelo modal. Testes: UI 65, tsc limpo.
- **Issue 27 fechada (DESK no SETUP)** e **migração do legado concluída**: modo DESK no header do SETUP (universo/banco de 64 canais, stream 25 Hz, soltar canal, Reset universo) — `ui/src/setup/desk/DeskView.tsx`. Nada clássico é montado no app; quarentena no repo. Testes: UI 66, tsc limpo.
- **Issue 11 fechada (fanning de paletas)**: `Palette::values_from_fixtures` com `valueFactor` (Flat/Linear/Sine/Square/Saw), ordenação por posição (X/Y/Z asc/desc/centered) e `FanValue` por tipo; posições do `<Monitor><FxItem>` parseadas no `Doc` (`fixture_position`). UI fora do v1. Testes: engine 131.
- **Issue 14 fechada (assistente)**: `console.generate` (grupos por nome com acento dobrado, 4 cenas — 3 cores + Strobo nos canais Shutter — e vínculo nos slots vazios da página 0) + assistente abrindo com palco patchado e console vazio. Testes: cli 12, protocol 24, UI 66.
- **Issue 17 (parte `.QXF`)**: `fixture_def.import { filename, content }` — host valida (`FixtureDef::load`), grava no dir de definições, recarrega o cache e re-instancia o runtime; Library com file picker `.qxf` (sem drag-and-drop). `apply_edit`/`run_loop` agora levam `&mut FixtureDefCache` + `fixtures_dir`. **GDTF pendente** (container zip + tabela de atributos). Testes: cli 13, protocol 24, UI 67.
- **Issue 20 fechada (blind por-programmer)**: `programmer.blind { on }` — a camada do programmer sai do cálculo sem perder os staged (cenas/sliders seguem); no dock, LIVE = freeze (`engine.blind`), EDIT = blind de edição; `programmer.state` ganhou `blind`. Testes: engine 132, protocol 24, UI 68.
- **Issue 18 fechada (status das saídas)**: contador ArtDmx por saída (`LineController::output_frames`) + `output.state {universe, transmitting, hz}` (~1 Hz, janela de 1 s; transmitting segura 3 s pelo refresh do Standard); modal SAÍDAS e chip do header usam o dado real. QA WS: 49,8 Hz no universo 0. Testes: artnet 32, cli 13, UI 68.
- **Issue 21 (parte: Shutter/Gobo)**: `values_from_fixtures` resolve Shutter ("preset,percentual" com a tabela `QLCCapability::Preset` na ordem do fork; Open/Close = meio da faixa) e Gobo (DMX cru); `ChannelInfo` ganhou `capabilities` (`<Capability Preset Min Max>`). Zoom/Position3D e a edição de paletas na UI (decisão do Eric) seguem pendentes. Testes: engine 133.
- **Issue 28 fechada (menus de contexto)**: `react-contexify` fora de vez (dependência + `ui/src/ContextMenus/` + CSS `.contexify`) e padrão único em `ui/src/console/menus/` — `ContextMenu.tsx` (clamp na janela, backdrop, Escape, tokens) + um arquivo por menu (`CellMenu.tsx` é a referência). Regra na skill `console-ui`. Testes: UI 69, tsc limpo; grafo regenerado.
- **Issue 29 fechada (lib de menu de contexto)**: o renderer virou a lib local `ui/packages/context-menu/` (fonte TS, sem build, peer react, Apache-2.0) consumida por alias (`vite.config.ts` + `tsconfig` paths) — clamp **medido**, listener único com refs (sem re-inscrição), foco no primeiro item + ↑↓/Home/End/Escape com devolução ao gatilho, itens `disabled` e estilo **Tailwind-first** (classes com os tokens do console; `@source` no `styles.css`; `tailwindcss` peer opcional). `PlaybackGrid` usa `useContextMenu<FunctionInfo>()`; `CellMenu` só define itens/ações. Grafo (nó ui) passa a listar `packages/`. Testes: UI 72, tsc limpo; build gera as classes do pacote.

## Tentativas descartadas / problemas

- `docs/memory/DECISIONS.md` (log paralelo) — descartado: duplicaria `docs/adr/`.
- `docs/skills/<nome>/SKILL.md` — descartado: não é descoberto pelo OpenCode; skills moram em `.opencode/skills/`.
- Skill `gate-oraculo` e `funcao-engine` — adiadas (regra dos 2×); criar quando o fluxo repetir.
- No teste do host, `Workspace::load(PROJECT)` falhou: `load` recebe **XML**, não caminho — usar `include_str!` (como o engine).
- UPDATE com "só alterados" é merge: canal solto no programmer volta ao valor da cena (não remove o canal da cena) — aceito na v1.
- Apagar/apagar funções das telas clássicas usavam `confirm`/`prompt` — que o WebView2 não implementa; migrado para confirmação inline.

## Próximo passo exato

- **Issues restantes**: **21** (Zoom/Position3D em `values_from_fixtures` — Position3D precisa da matriz do monitor; **edição de paletas na UI**: decidir onde vive + STORE/UPDATE com origem paleta), **23** (INV/SWAP/CURVA = `ChannelModifier` da **definição** no fork, não flag do patch — porte do parse + caminho de escrita; TROCAR MODO em lote = UI com seletor) e **17** (importar `.GDTF`: container zip + tabela de atributos, referência `plugins/gdtf` do fork).
- **Verificação visual pendente no app real** (acumulada): menu da célula (Carregar/Renomear/Apagar; posição clampada + teclado novos da lib — issues 28/29), UPDATE do dock, TEMPO do drawer, editor de matriz, DESK, status das saídas e o assistente "gerar console".
