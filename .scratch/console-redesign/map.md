# Console redesign — a UI segue o design (ver `docs/design.md`)

## Destination

O app do Open Lights passa a seguir a referência do design (6 quadros 1920×1080 desenhados no FigCraft; fonte em `docs/design.md`): shell de console com **SHOW** (LIVE / EDIT + drawer / BLIND) e **SETUP** (patch simples e técnico + modais), pools, grade de cenas, bancadas, programmer e patch — tudo em Tailwind. O engine entra neste passe com **grupos**, **paletas + programmer** e **blind**. O que não existir vira issue numerada aqui e fica com TODO desabilitado na UI.

Handoff: este mapa + `research/01-referencia.md` (tokens, copy, estrutura do `.figcraft`, pipeline de render) + as issues. A implementação é o somatório das issues abertas, na ordem dos blocos.

## Notes

- **Fontes de verdade**: `docs/design.md` (o FigCraft é o arquivo vivo do design — é de lá que saem a copy exata e os tokens, ver `research/01-referencia.md`); os exports XML foram arquivados fora do repo em `/Users/ericbafa/orca/workspaces/open-lights/bakekujira-design-archive/ui_ux/` (`01 · LIVE.xml` é export intermediário — ignorar; a grade dele está com o pitch antigo).
- **Convenções**: `GLOSSARY.md`, ADRs 0001–0004, `SPEC.md`, e o tracker local (`docs/agents/issue-tracker.md`): um diretório por esforço, mapa + uma issue por arquivo, `Type:`/`Status:`/`Blocked by:` no topo.
- **Semântica com o fork** (`/Users/ericbafa/www/qlcplus-LEGACY`): `QLCPalette` (`engine/src/qlcpalette.{h,cpp}`) é a base das paletas (tipos, XML, `valuesFromFixtures`); `FixtureGroup`/`ChannelsGroup` são os pools de grupos. **O console (pools/programmer/blind) não existe no C++** — o design é a fonte; precedente já registrado no esforço `.scratch/virtual-console` ("M2/M3 adotados no Open Lights antes de existirem no C++"). Sem oráculo ⇒ testes próprios + comparação visual.
- **Estilo**: Tailwind v4 em tudo (`@theme` para tokens); fontes empacotadas no app offline — Inter + JetBrains Mono (OFL) em `ui/public/fonts` com `@font-face`. Sem CSS por classe novo; o CSS antigo só sobrevive enquanto existir tela antiga montada.
- **Aceite**: comparação tela a tela com os renders da referência (regeneráveis pelo pipeline do `research/01-referencia.md`); sem pixel-diff.
- **Trabalho não commitado**: há mudanças pendentes (VC + ContextMenus e os arquivos de design, hoje fora do repo). Antes de qualquer mudança: commit único para não perder nada. As telas clássicas (VC/Simple Desk/Monitor/Editores) e os ContextMenus ficaram em **quarentena** (issue 22 fechada) — fora do app, no repo.
- **Fora de escopo deste esforço**: entradas externas, i18n, touch, temas opt-in, paridade de escrita `.qxw` do redesenho (só leitura + campos opcionais).

## Decisões fechadas (22/nov/2026)

1. **Grade PLAYBACK = cenas (funções)**: células = funções do projeto — `Scene` verde, `RGBMatrix` vermelho, outras âmbar; vazias tracejadas; meta `N/48 CENAS`; numeração sequencial na v1 (slots estáveis = issue 12). "+" cria cena (`scene.create`); STORE em célula vazia grava (issue 13 cobre célula ocupada/UPDATE).
2. **Simple Desk, Monitor e Editores saem da navegação**: ficam como rotas internas sem restyle (Editores abre pelo menu de contexto da célula); destino definitivo = issue 22.
3. **Engine entra neste passe**: E1 grupos, E2 paletas + programmer (aplicar em seleção), E3 blind. Bancadas v1 = faders dos sliders da VC com o visual da referência; master-dimmer por grupo = issue 15.
4. **Escopo**: os 6 quadros numa passada; todo buraco vira issue com TODO desabilitado na UI.
5. **Blind = parar de emitir ArtDmx** (o nó segura o último frame = "SAÍDA CONGELADA"), engine continua rodando. Blind "só do programmer" = issue 20.
6. **Copy pt-BR exatamente como no design**, exceto o typo "APARELHOS PATCHEADOS" → **"PATCHADOS"**.
7. **Hierarquia de saída do programmer**: fader próprio na prioridade `Override` (1) com flag `OVERRIDE` — funções (Auto 0) perdem; Flash (2) e Simple Desk (3) continuam vencendo, como numa mesa.
8. **Paletas**: porte do core (`Dimmer` e `Color` aplicáveis; `Pan/Tilt/PanTilt` se os ranges das defs existirem/entrarem; `Shutter/Gobo/Zoom/Position3D` só listar). **Fanning não é aplicado** na v1 (round-trip preservado; issue 11).

## Fatias

Ordem de dependência; cada fatia deixa o app rodando. Paralelismo possível entre engine (E) e UI (S) — a UI usa estado vazio/TODO até a fatia de engine chegar.

| # | Fatia | Escopo | Depende |
|---|---|---|---|
| 01 | **S0 · Fundação visual** | tokens `@theme`, fontes, shell (TopBar/SideDock/StatusBar), rota `show\|setup` | — |
| 02 | **E1 · Grupos** | `query.groups`/`groups.list` + `group.create/set_fixtures/delete` | — |
| 03 | **S1 · SHOW · LIVE** | pools (grupos reais), grade de cenas, bancadas, status, STORE básico | 01, 02 |
| 04 | **E2a · Paletas** | porte do core `QLCPalette` + `query.palettes` + `values_from_fixtures` | — |
| 05 | **E2b · Programmer** | seleção + valores staged + `apply_palette` + `clear` + `store` + eventos | 04 |
| 06 | **E3 · Blind** | flag no engine + host para de emitir ArtDmx + evento | — |
| 07 | **S2 · SHOW · EDIT + BLIND** | drawer completo, chrome âmbar/vermelho, GRAVAR AQUI, fader alterado | 05, 06 |
| 08 | **S3 · SETUP · SIMPLES** | Library, cards agrupados, DIP switch, régua, conflito + resolver | 01, 02 |
| 09 | **S4 · SETUP · TÉCNICO + modais** | tabela densa + lote, SAÍDAS, ADICIONAR FIXTURE, assistente | 02, 08 |
| 10 | **S5 · Limpeza e aceite** | telas antigas fora do nav, CSS morto, testes, docs, aceite visual | 03, 07, 08, 09 |

## Mapeamento referência → hoje (resumo)

| Referência | Dado/comando | Status |
|---|---|---|
| Grade PLAYBACK | `query.functions` + `function.state` + `function.set_status`; fade via `query.scene` | ✅ ligável |
| STORE em célula vazia | `dmxdump.to_scene` (v1) → `programmer.store` (05) | ✅ |
| Pools GRUPOS | `FixtureGroup` no `.qxw`/`doc.rs`, sem protocolo | E1 |
| Pools CORES / POSIÇÕES & EFEITOS | `QLCPalette` do fork; engine do OL mantém opaco | E2a |
| Bancadas (8 faders + FLASH/GO/TOGGLE) | sliders da VC (`widget.set_value`, `slider_mode`); grupo-master = issue 15 | ✅ parcial |
| Header MASTER / BLACKOUT / SETUP | `grandmaster.set` / `engine.blackout` / rota | ✅ |
| Header BPM / TEMPO (tap) | — | issue 19 |
| Dock STORE/UPDATE/CLEAR/BLIND | CLEAR/STORE = programmer (05); UPDATE com origem = issue 13; BLIND = E3 | ✅ |
| Drawer DIMMER/PAN/TILT/COLOR/TEMPO | programmer (05); DMX OUT = `query.channels` | ✅ parcial |
| SETUP aparelhos/DIP/régua/conflito/reendereçar/excluir/adicionar | `query.fixtures/patch/fixture_defs`, `fixture.add/set_patch/set_mode/delete`; DIP/ocupação/conflito = cliente | ✅ |
| SETUP SAÍDAS DMX/REDE | `patch.set_output` (só Art-Net; status por universo = issue 18) | ✅ parcial |
| LOCATE/TESTAR, INV PAN/TILT, SWAP, CURVA, lote | — | issue 16 |
| Import .GDTF/.QXF, assistente de console | — | issues 17, 14 |

## Riscos

- **E2 é a fatia grande**: paletas + programmer definem semântica nova (sem oráculo). Mitigação: porte do core do `QLCPalette` (ADR-0004), testes unitários de `values_from_fixtures` sobre o corpus, prioridade `Override` espelhando o fork.
- **Pan/Tilt**: depende de degrees→DMX das defs (`positionToValues`); se o parser de ranges não existir, entra na fatia ou POSIÇÕES fica read-only (issue 21).
- **`PÁGINA 1` / 48** na v1 é apresentação (numeração sequencial, sem paging): issue 12.
- **Bancadas "de grupos"** só depois da issue 15; v1 mostra os sliders do `.qxw` (Legacy.qxw tem sliders reais, aceitável no harness).
- **Blind congela tudo** (não é "edição invisível"): documentado e aceito na v1; issue 20.
- Trabalho não commitado corre risco até o commit de segurança.

## Issues

**Deste passe**: 01–10 (ver `issues/`).
**Futuro (needs-triage)**: 17 importar .GDTF (o `.QXF` já entrou) · 21 (parte: Shutter/Gobo já entram) Zoom/Position3D + edição de paletas na UI + STORE/UPDATE com origem paleta · 23 INV/SWAP/CURVA (channel modifiers da def no fork, não flags do patch) + TROCAR MODO em lote.
**Feitas depois do passe**: 15, 16, 19, 24, 12, 13, 22, 25, 26, 27, 11 (fanning), 14 (assistente), 20 (blind) e 18 (status das saídas). **A migração do legado está fechada** (nada clássico no app; quarentena no repo).
**QA de interface (26/nov/2026)**: **30–49** abertas (needs-triage) — varredura do console e do SETUP contra a referência; ver o Comment abaixo. Destaques: **44** (sem salvar projeto na UI), **30** (drawer não mostra os valores carregados), **31** (STORE não desarma), **32** (erros do engine invisíveis).

## Comments

- **22/nov/2026** — plano fechado com o Eric em 4 decisões (grade=cenas; telas antigas fora do nav; engine com grupos+paletas+blind; os 6 quadros numa passada). Extração do design (tokens/copy/estrutura) em `research/01-referencia.md`.
- **22/nov/2026 — progresso**: fechados E1 (grupos), S0 (fundação), S1 (LIVE), E2a (paletas), E2b (programmer), E3 (blind) e S2 (EDIT + BLIND) — commits `46a4d49`, `3a5bc18`, `9871f84`, `79bf6ac`, `fe11c9c`, `bc88098`, `e679eb8`. O S3 (SETUP simples) foi implementado em paralelo e entrou no `fe11c9c`; S4 (técnico + modais) em andamento; S5 (limpeza/aceite) pendente. Bugs pré-existentes corrigidos no caminho: `function_info` desatualizado (create/rename/STORE não apareciam no `functions.list`) e colisão das classes legadas `.grid`/`.cell` com as utilities (a grade nova renderizava 16 colunas). Nomeação de cena saiu do `window.prompt` (não existe no WebView2) para input inline na célula.

- **22/nov/2026 — fatias fechadas**: E1, S0, S1, E2a, E2b, E3, S2, S3 e S4 implementados e commitados; S5 (limpeza/aceite) fechado com aceite visual dos 6 quadros a 1920×1080 no app real. Restam as issues 11–22 (fanning, persistência de páginas, UPDATE, assistente, bancadas por grupo, locate/invert/curva, import, saídas por universo, BPM, blind por-programmer, paletas restantes, destino das telas clássicas). Os testes que gateiam o esforço: `cargo test --workspace` (193) e `npm --prefix ui test` (53).

- **26/nov/2026 — issue 12 fechada** (página de console): bloco `<ConsolePage>` opcional no `<Engine>` (`<Cell Slot Function/>`), comandos `query.console`/`console.set_cell` e `page`/`slot` opcionais em `scene.create`/`programmer.store`/`dmxdump.to_scene`; a grade lê a página e funções soltas preenchem as lacunas (arquivo antigo abre sequencial). Decisões: página independente da VC; `12/48 CENAS` = ocupados/48. Destranca a issue 13. Testes: Rust 203, UI 60; QA headless validou create→bind→save.

- **26/nov/2026 — issue 13 (parte)**: STORE sobre célula ocupada reescreve a cena vinculada (mesmo id/nome) em vez de criar outra — antes a cena anterior ficava órfã e reaparecia preenchendo outra célula. Engine `console_cell_scene`/`scene_clear_values`; host `ProgrammerStore` substitui quando o slot tem cena; UI grava com STORE armado sobre célula de cena. Falta o UPDATE (exige rastrear a cena carregada no programmer) e STORE de paleta. Testes: engine 124, UI 61.

- **26/nov/2026 — issue 13 fechada (UPDATE)**: carregar a cena no programmer (menu de contexto da célula) e UPDATE gravando só os canais alterados desde o load; `programmer.state` ganhou `origin`; STORE/UPDATE reemitem o estado do programmer (a UI ficava velha depois do STORE). Decisões com o Eric: sem diálogo de confirmação; só alterados; origem paleta movida para a 21. QA WS real: 32 valores, só o alterado mudou, persistiu no reload. Testes: Rust 126+24+10, UI 63.

- **26/nov/2026 — issue 22 fechada (corte do legado)**: a rota interna dos Editores (F2) morreu; `App`/`ConsoleApp`/`ShowScreen`/`PlaybackGrid` sem legado; o menu da célula virou a casa das ações (Carregar no programmer/Renomear inline/Apagar em 2 toques — sem `prompt`/`confirm`, que não existem no WebView2); `query.widgets` saiu do boot. VC/SimpleDesk/Monitor/Editores + ContextMenus em **quarentena** (fora do app, código e testes no repo). Lacunas viraram issues **25** (velocidades), **26** (editor de matriz) e **27** (DESK no SETUP técnico). Testes: UI 63, tsc limpo.

- **26/nov/2026 — issue 25 fechada (TEMPO do drawer)**: FADE/DELAY editam a cena carregada no programmer (origem do UPDATE) via `function.set_speed`; commit no blur/Enter; sem origem ficam desabilitados. Mapeamento assumido: FADE = FadeIn, DELAY = FadeOut (o engine não tem delay; Duration fica de fora). Testes: UI 64.

- **26/nov/2026 — issue 26 fechada (editor de matriz)**: "Editar matriz…" no menu da célula abre o editor em **modal do console** (Duração/Fade/FadeOut em segundos, velocidade, modo/ordem/blend/direção, cores, propriedades e preview animado). `SpeedInput` foi extraído do drawer e é reusado. Testes: UI 65, tsc limpo.

- **26/nov/2026 — issue 27 fechada (DESK no SETUP)**: o header do SETUP ganhou o modo **DESK** (Simples | Técnico | Desk) com o porte do Simple Desk para Tailwind: universo + banco de 64 canais, stream a 25 Hz, soltar canal e Reset universo. **Migração do legado fechada**: nada clássico montado no app. Testes: UI 66, tsc limpo.

- **26/nov/2026 — issue 11 fechada (fanning)**: `values_from_fixtures` aplica fanning (Linear/Sine/Square/Saw portados fielmente; dimmer/color/pan/tilt/pan-tilt) e as posições vêm do `<Monitor><FxItem>` (Doc). Sem UI no v1 (decisão). Testes: engine 131 (5 novos).

- **26/nov/2026 — issue 14 fechada (assistente)**: `console.generate` cria grupos por nome (Palco/Frente/Aéreo/Piso), 4 cenas prontas (3 cores via paletas temporárias + Strobo Rápido nos canais Shutter) e vincula nos primeiros slots vazios da página 0. O assistente agora abre com **palco patchado + console vazio** (uma vez por sessão). Testes: cli 12, protocol 24, UI 66.

- **26/nov/2026 — issue 17 (parte: `.QXF`)**: `fixture_def.import` grava a def no diretório de definições, recarrega o catálogo e re-instancia o runtime; a Library abre um file picker `.qxf` (sem drag-and-drop). `.GDTF` segue pendente (container zip + tabela de atributos). Testes: cli 13, protocol 24, UI 67.

- **26/nov/2026 — issue 20 fechada (blind por-programmer)**: `programmer.blind` tira só a camada do programmer do cálculo (staged fica; show segue no fio) e o dock resolve pelo modo — LIVE congela (`engine.blind`), EDIT fica invisível. `programmer.state` ganhou `blind`. Testes: engine 132, protocol 24, UI 68.

- **26/nov/2026 — issue 18 fechada (status das saídas)**: contador de ArtDmx por saída no `LineController` + evento `output.state { universe, transmitting, hz }` a ~1 Hz; modal SAÍDAS com `● Transmitindo NHz`/`○ Offline` reais e chip `SEM SAÍDA` no header. USB-DMX/Enttec seguem desabilitados (rig é Art-Net). QA WS real: `hz=49.8`. Testes: artnet 32, cli 13, UI 68.

- **26/nov/2026 — issue 21 (parte: Shutter/Gobo)**: `values_from_fixtures` resolve Shutter (tabela `QLCCapability::Preset` na ordem do fork + `<Capability>` parseadas no `ChannelInfo`) e Gobo (DMX cru). Zoom/Position3D e a edição de paletas na UI seguem pendentes. Testes: engine 133.

- **26/nov/2026 — issue 28 fechada (menus de contexto)**: `react-contexify` removido de vez (dependência, `ui/src/ContextMenus/`, uso na VC em quarentena, bloco `.contexify` do CSS) e menus padronizados em `ui/src/console/menus/` — renderer único `ContextMenu.tsx` (clamp na janela, backdrop, Escape, tokens) + um arquivo por menu (`CellMenu.tsx` como referência); a tela só guarda `{x,y,payload}` no `onContextMenu`. Regra fixada na skill `console-ui`. Testes: UI 69, tsc limpo.

- **26/nov/2026 — issue 29 fechada (lib de menu de contexto)**: o renderer da 28 virou a lib local `ui/packages/context-menu/` (fonte TS, sem build, peer react, Apache-2.0) consumida por alias (`vite.config.ts` + `tsconfig` paths); melhorias: clamp **medido**, listener único com refs, foco no primeiro item + teclado ↑↓/Home/End/Escape com devolução ao gatilho, `disabled`, estilo **Tailwind-first** (classes com os tokens do console; `@source` no `styles.css`; `tailwindcss` peer opcional). Definição dos menus segue por tela em `ui/src/console/menus/` (`CellMenu`). Grafo (nó ui) passa a listar `packages/`. Testes: UI 72, tsc limpo; build gera as classes do pacote.

- **26/nov/2026 — QA de interface (varredura, sem mudança de código)**: console SHOW e SETUP varridos contra a referência + senso comum (dois passes independentes, um por tela), com os achados registrados em **issues 30–49** (needs-triage). Principais: **44** sem salvar/abrir projeto na UI (edições se perdem — o `engine.save_project` não tem botão); **30** o drawer não mostra os valores staged (load de cena "invisível" — foi o que motivou a varredura); **31** STORE não desarma após gravar e clique armado liga a função; **32** eventos `error` descartados (UPDATE silencioso, paleta sem seleção, etc.); **33** fader alterado do quadro 02 não existe; **34** páginas do console sem navegação/vínculo (`console.set_cell` sem UI); **35** grupos sem renomear/editar/apagar; **36** modo "UV" da matriz grava "Uv" e cai em RGB (bug); **37** conexão sem indicador; **39** subscriptions sem unsubscribe (drawer/DESK); **40** ações destrutivas do SETUP sem confirmação; **41** `fixture.add` sem ids (previsão max+1); **43/45** universos (criar/remover; staleness de `state.universes` + validação); **46** alerta de conflito nomeia o vencedor errado (regra UI ≠ engine); **47** modal SAÍDAS persiste defaults/cria `<Output>`; **48** DESK (canal 0-based, valor pós-GM); **49** panic sem UI. Fora do escopo: kinds sem editor (Chaser/EFX — F3 do plano de construção) e a verificação visual no app real segue pendente.

- **26/nov/2026 — QA lote 1 (issues 31/32/33/36/37/44 + item 1 da 38)**: fechados o **STORE desarmar** (e clique armado não ligar a função, em qualquer kind), o **toast de erro** do engine (`ErrorToast` no ConsoleApp), a **bancada vermelha** com valor staged, o **modo UV** do editor de matriz, o **indicador de conexão** (SHOW + SETUP) e o **salvar projeto** (botão nos dois headers + Ctrl/Cmd+S); o BPM do header passou a commitar no blur/Enter (item 1 da 38). Testes: UI 80 verdes (8 novos), tsc limpo. Segue pendente de decisão a **30** (contrato do drawer — engine semântico vs mapa de canais).

- **26/nov/2026 — issue 30 fechada (drawer reflete o programmer)**: decisão com o Eric — o engine emite valores **semânticos** por fixture selecionada e o controle é **uniforme pela seleção**. `programmer.state` ganhou `fixture_values` (dimmer/RGBW/pan-tilt em graus; fallback para a base da origem depois do UPDATE, que esvazia os staged); o drawer reflete nos controles e volta aos defaults sem valores. Testes: Rust workspace verde (engine 134, protocol 24); UI 81, tsc limpo.

- **29/nov/2026 — issue 39 fechada (unsubscribe)**: sair do EDIT/drawer e do DESK envia `subscribe {channels: [], channels_hz}` — assinatura vazia = host não emite `channels.values` (zero mudança de Rust: `subscription()`/`channels_hz()` já filtram vazio); 1 linha no README do protocolo. Quarentena (`ui/src/screens/*`) assina sem limpar, intocada. Testes: UI 81, protocol 24, tsc limpo.

- **29/nov/2026 — issue 46 fechada (vencedor do conflito)**: `overlaps(cards, order)` usa a ordem do arquivo (a mesma do `fixtures.list`) e o vencedor por par é a primeira nela — espelho da regra do engine ("a primária define o canal"); alerta e destaque de cards passam a nomear quem a saída segue. Zero mudança de Rust. Testes: UI 81, tsc limpo.

- **29/nov/2026 — issue 49 fechada (panic)**: botão PANIC no TopBar ao lado do BLACKOUT, 2 toques inline ("Parar tudo?"), emite `engine.stop_all`; `fade_and_stop_all` ficou de fora (follow-up se pedido). Testes: UI 83 (2 novos), tsc limpo.

- **29/nov/2026 — issue 40 fechada (confirmações destrutivas)**: 2 toques inline no excluir em lote (com o alcance: "cenas que os usam perdem os valores"), excluir por linha, reset universo e resolver automático; 1º toque arma, ✕ cancela sem emitir. `.qxf` com nome existente (overwrite silencioso) ficou como follow-up de decisão. Testes: UI 83, tsc limpo.

- **29/nov/2026 — issue 34 fechada (páginas do console)**: navegação ‹/› local + `console.add_page` (schema/dispatch/host/engine; página vazia sobrevive ao round-trip); menu da célula com Mover para… (armado-e-clicar, destino ocupado = troca) e Desvincular; célula vazia com Vincular função… (modal). Decisão do Eric: navegar + criar na UI. Fill de soltas só na primeira página. Testes: engine 134, protocol 24, cli 13, UI 84, tsc limpo.

- **29/nov/2026 — issue 35 fechada (gerenciar grupos)**: menu no botão do grupo — Renomear… (group.rename novo: schema/dispatch/host/engine), Editar fixtures… (modal toggle → group.set_fixtures) e Apagar (2 toques). Testes: engine 134, protocol 24, cli 13, UI 85, tsc limpo.

- **29/nov/2026 — issue 41 fechada (fixture.add + grupo)**: `fixture.add {group?}` — host appenda a fixture criada no mesmo EditRequest (id devolvido pelo `fixture_add`) e reemite fixtures.list + groups.list; popover sem previsão de ids. Decisão do Eric: host vincula. Testes: engine 134, protocol 24, cli 14, UI 85, tsc limpo.

- **29/nov/2026 — issue 43 fechada (criar/remover universos)**: `patch.add_universe`/`patch.remove_universe` novos (schema/dispatch/host/engine, reemitem patch.list e reinstanciam o timer); régua com + e × em 2 toques; store deriva `universes` do patch.list. Decisão do Eric: remover com fixtures recusa, nada realocado; último universo não sai. Testes: engine 135, protocol 24, cli 15, UI 85, tsc limpo.

- **29/nov/2026 — issue 47 fechada (modal SAÍDAS)**: envio só do que mudou (apply sem mudança = nenhum patch.set_output e nenhum <Output>), IP vazio limpa outputIP+outputUni no host, drafts resync com patch.list. Limitação: limpar só o outputUni não tem representação. Testes: engine 136, protocol 24, cli 15, UI 86, tsc limpo.

- **29/nov/2026 — issue 48 fechada (DESK 1-based + valor pós-GM)**: DESK mostra canais 001–512 e banco 001–064 (comandos seguem 0-based); cabeçalho avisa que o valor do stream é pós-GM. Sem modo pré-GM no protocolo (não pedido). Testes: UI 86, tsc limpo.

- **29/nov/2026 — issue 45 fechada (universos stale/validação)**: staleness já resolvida pela 43 (store deriva universes do patch.list); validação nova — `knownUniverses(patch)` recusa universo inexistente no modal ADICIONAR e no patch do TÉCNICO (reverte), e o host devolve `error` no `fixture.add`. Testes: engine 136, protocol 24, cli 15, UI 87, tsc limpo.

- **29/nov/2026 — issue 42 fechada (polimento SETUP)**: 7 de 8 nits — locate com rótulo dinâmico, TODOs 16→23, busca da Library por canais (7ch), aviso de def ausente, Testar por teclado, Modal com foco/Tab trap e popover sem close-on-outside, assistente por projeto. Item 7 (perder estado ao trocar modo) fora: redesign de estado, follow-up. Testes: UI 87, tsc limpo.

- **29/nov/2026 — issue 38 fechada (polimento console, itens 2–8)**: meta só cenas (≤48) e aria-label por kind, Esc cancela SpeedInput, preview da matriz com intervalo estável + velocidade ≥0.1 + Enter em PropertyInput, grupo vazio desabilitado, FLASH com pointercancel, Shift+F10/ContextMenu na célula, sceneStates invalidado e aria-valuenow/min/max no resize. Item 6 parcial (master mudado durante FLASH não protegido), item 7 sem "⋯" visual. Testes: UI 87, tsc limpo.

- **29/nov/2026 — issues 17/21/23 fechadas (final do esforço)**: 17 QXF-only (GDTF fora do v1, decisão do Eric); 21 Zoom em values_from_fixtures + edição de paletas no pool (menu + form inline, comandos palette.* ) — Position3D fora; 23 ChannelModifiers da definição (Invert/Curve no programmer; colunas somente-leitura) + trocar modo em lote com modal. Decisões do Eric registradas nas issues. Testes: engine 139, protocol 24, cli 15, UI 89, tsc limpo.

- **29/nov/2026 — fechamento dos esforços restantes**: `construcao` f13 (watchdog Lua + receita HRT) e f3 (EFX portado: 10 algoritmos, propagação, modos PanTilt/Dimmer/RGB, `query.efx`/`efx.set_property`/`efx.state`, editor no console; Cue List/Simple Desk superseded pelo console — decisão do Eric) fechadas; `virtual-console` tickets 11–17 superseded (telas clássicas em quarentena pela issue 22). Fica aberto só o f17 (aceite do culto real — execução do Eric). Testes: engine 147, protocol 25, cli 15, artnet 32, UI 90, tsc limpo.
