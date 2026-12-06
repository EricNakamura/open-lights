# Matrizes (RGBMatrix) — auditoria de QA

> **Somente diagnóstico.** Nenhum arquivo de app foi alterado; tudo abaixo vive em
> `.scratch/matrizes-qa/`. As issues estão numeradas de `01` e agrupadas por causa.

## Pergunta

"Algumas coisas não funcionam na tela de matrizes, por exemplo o **modificador de
velocidade** não responde, entre outras coisas." O alvo é separar **quebrado**
(não faz nada), **placebo** (a UI promete, o engine ignora), **parcial** (funciona
num caminho e falha no show) e **confuso** (funciona, mas o operador não vê).

## Método

1. Leitura do fluxo completo: controle → `Command` → `dispatch` → `EditRequest` →
   `edit.rs` → `reload_*` → runtime (`MasterTimer`/`RgbMatrix`) → evento de volta →
   reducer do store → controle. Arquivos lidos: `ui/src/setup/functions/MatrixGallery.tsx`,
   `ui/src/console/modals/MatrixEditor.tsx`, `ui/src/console/grid/PlaybackGrid.tsx`,
   `ui/src/console/menus/CellMenu.tsx`, `ui/src/console/bank/Bank.tsx`,
   `ui/src/console/bank/FaderConfigModal.tsx`, `ui/src/store.ts`,
   `packages/protocol/{README.md,src/schema.rs,src/dispatch.rs}`, `apps/cli/src/lib.rs`,
   `packages/engine/src/{rgbmatrix.rs,mastertimer.rs,edit.rs}`, e a spec de referência
   `.scratch/construcao/notes/f13b-semantica-rgbmatrix.md` (comportamento do fork).
2. **Engine, empírico:** harness próprio em `.scratch/matrizes-qa/harness/`
   (crate isolado que só *consome* `openlights-engine`; nada do app foi tocado).
   Carrega o corpus real `packages/engine/testdata/Legacy.qxw` + `sine.lua` e mede
   fase/tick, duração, cor de saída e a ação do Speed Master.
   ```
   cargo test --manifest-path .scratch/matrizes-qa/harness/Cargo.toml -- --nocapture
   # 12 testes, 12 verdes
   ```
3. **Ponta a ponta, empírico:** `openlights serve` com uma **cópia** do Legacy em
   diretório temporário (o projeto de teste não foi salvo no repo) + cliente
   WebSocket real; canais medidos com `subscribe`/`query.channels`, estado com
   `query.rgbmatrix`, persistência com `engine.save_project` + reabrir outro
   servidor no mesmo arquivo.
   ```
   target/debug/openlights serve --project <tmp>/legacy.qxw \
     --fixtures packages/engine/testdata --scripts packages/engine/testdata --port 9791
   node .scratch/matrizes-qa/ws-audit.mjs 9791 openlights-dev <tmp>/legacy.qxw
   node .scratch/matrizes-qa/ws-reopen.mjs 9792 openlights-dev   # outro servidor no arquivo salvo
   ```
4. **UI, empírico:** teste temporário `ui/src/console/modals/matrix-audit.test.tsx`
   com client falso (6 verdes, `npm --prefix ui test` = 204 verdes com ele), provando
   qual comando sai de cada controle, o passo fixo da prévia e o catálogo preso na
   troca de projeto. **O arquivo foi apagado depois** — a árvore de app está limpa
   (`git status` só mostra `.scratch/matrizes-qa/`).

## Resultado por controle

Legenda do veredito: **OK** · **parcial** (só depois de reiniciar/num caminho) ·
**placebo** (não produz efeito) · **confuso** (funciona, mas o operador não vê).

| Controle | Comando | Efeito na matriz **rodando** | Estado que a UI mostra | Veredito |
|---|---|---|---|---|
| Chip de grupo | local (`GroupInfo.matrix`) | — | engine calcula `accepts_matrix` | **OK** |
| Galeria/busca | local | — | `rgbmatrix.scripts.matrices` | **OK** |
| **Aplicar** | `rgbmatrix.create` | cria 1× e reusa o par grupo×script | `rgbmatrix.created` + `functions.list` | **OK** (com ressalva na 10) |
| **Rodar agora** | `function.set_status` | liga/desliga de fato | `function.state` só em comando | **parcial** (03) |
| **Vincular célula** | `console.set_cell` | grava no `.qxw` e sobrevive | `console.list` | **confuso** (10) |
| Play/pause da prévia | local | — | — | **OK** |
| Fase arrastável | `rgbmatrix.preview` | só o canvas | `rgbmatrix.map` | **OK** |
| **Tempo** (Tempo/Batidas) | `rgbmatrix.set_property tempo` | **não** (só no próximo start) | volta `rgbmatrix.state` do template | **parcial** (01) |
| **Duração** | `function.set_speed` | **não** (só no próximo start) | template | **parcial** (01) |
| **Velocidade ×** | `rgbmatrix.set_speed_multiplier` | **sim** (fase × base — medido 3,33× com 3/0,9) | template (sem o master) | **parcial**: palco sim, prévia não (02/04) |
| **Modo** (ControlMode) | `rgbmatrix.set_option` | **não** (só no próximo start) | template | **parcial** (01) |
| **Ordem** (RunOrder) | `rgbmatrix.set_option` | **não** (só no próximo start) | template | **parcial** (01) |
| **Blend** | attr `BlendMode` | **não** (só no próximo start) | template | **parcial** (01) |
| **Direção** | `rgbmatrix.set_option` | **não** (só no próximo start) | template | **parcial** (01) |
| **Cores 0–1** | `rgbmatrix.set_color` | **não** (só no próximo start) | template | **parcial** (01) |
| **Cores 2–4** | `rgbmatrix.set_color` | nunca (nem no start) | template | **placebo** (07) |
| **Propriedades** | `rgbmatrix.set_property` | **não** (só no próximo start) | template | **parcial** (01) |
| FadeIn/FadeOut (só no modal) | `function.set_speed` | **não** (só no próximo start) | template | **parcial** (01/08) |
| BPM global | `engine.set_bpm` | **sim** se a matriz já está em Batidas (medido 2,00×) | `state.bpm` | **OK** |
| **Speed Master** (bancada) | `console.fader_value` | sim; 0 congela (fase idêntica em 5 ticks) e 255 = 3,98× | só o × do fader | **parcial/confuso** (04) |
| **Fader Velocidade** (por função) | `console.set_fader speed` | **invertido**: 2,00× no fader = dobro da duração (metade da velocidade); base velha cospe por cima de uma Duração nova (400 → 1654) | × do fader, não a duração real | **confuso/parcial** (05) |
| Célula da matriz | `function.set_status` | liga/desliga | `running` fica stale após SingleShot | **parcial** (03) |
| Menu "Editar matriz…" | abre `MatrixEditor` | mesma fonte de comandos da galeria | — | **confuso** (08) |
| Persistência | `engine.save_project` | `<SpeedMultiplier>`, `<Tempo>`, `<Property>`, `<Color>`, `<RunOrder>`, `<Direction>`, `BlendMode`, `<Speed Duration>` e `<Cell>` voltam iguais | — | **OK** |

## Provas (números)

Harness (`harness/tests/matrices.rs`, 12/12 verdes):

| Teste | Medida |
|---|---|
| `speed_multiplier_reaches_the_running_matrix` | Δfase/tick 0,022005 → 0,073350 (~3,33× = 3/0,9) |
| `duration_edit_does_not_reach_the_running_matrix` | template 100 ms, runtime 818 ms, Δfase continua 0,022005 |
| `tempo_and_beats_edit_do_not_reach_the_running_matrix` | template `Beats`, runtime `Time`, Δfase continua 0,022005 |
| `performance_options_do_not_reach_the_running_matrix` | runtime `Loop`/Forward/cor1 `None`/resolution 12; template `PingPong`/Backward/`0xFFFF0000`/24 |
| `properties_only_reach_the_template` | runtime continua `orientation=Horizontal` |
| `reload_matrix_keeps_the_running_phase` | fase 0,220049 → 0,256724 (não reinicia) |
| `bpm_changes_a_running_beats_matrix_live` | 120 BPM 0,014400 → 240 BPM 0,028800 (2,00×); BPM 0 = 0,014400 |
| `speed_master_freezes_and_scales_a_running_matrix` | 1× 0,022125 → 4× 0,088020 (3,98×); 0% fase idêntica em 5 ticks, `running` segue true |
| `displayed_speed_is_multiplied_by_the_speed_master` | UI 0,9×; runtime 0,9049× no master 128; master 0 → `paused` com a UI mostrando 0,9 |
| `per_function_speed_fader_clobbers_a_later_duration_edit` | fader 192 → 1636 ms; edição para 400; fader 193 → **1654** (base 818 reaplicada) |
| `single_shot_stops_without_an_event` | `is_running(15)` false após ~7,4 s; nenhum `function.state` sai do tick |
| `colors_2_to_4_have_no_effect_on_the_output` | ciclo branco→vermelho: R ≥ G em 200 ticks (cor 2 verde nunca aparece) |

WebSocket real (`Legacy.qxw` em `/tmp`, ids `4/8/15`):

- `function.set_status 8 running` → `subscribe` 25 Hz: canal branco (5) varia 251 (spread).
- `rgbmatrix.set_option ControlMode=Dimmer` com a matriz rodando: estado responde
  `dimmer`, mas em 700 ms o branco continua animando (spread 34) e o dimmer fica
  **0**; parar+iniciar → dimmer 254 / branco 225. Prova causal do "só no restart".
- `SingleShot` (id 15): `query.functions` mostra `running:false` após ~7,4 s; a
  única `function.state` da janela é a de start (`running:true`). Nenhum stop.
- `rgbmatrix.create` grupo 1 × "Varredura Lua": `created:true` (id 21); repetir:
  `created:false` no mesmo id. `query.rgbmatrix_scripts` passa a listar o par.
- `console.set_cell` página 0 slot 21 → `console.list` com a célula; salvar e
  reabrir noutro processo devolve a célula e **todos** os parâmetros
  (`speed_multiplier 2.5`, `tempo Beats`, `duration 2500`, cor 1 `0xFFFF0000`,
  `resolution 20`, `PingPong`, `Additive`, `Backward`, `Dimmer`).
- `groups.list`: os dois grupos do corpus vêm `matrix:true`.

## Lista ranqueada

| # | Issue | Veredito | Severidade | Esforço |
|---|---|---|---|---|
| 01 | Matriz rodando ignora tudo menos a Velocidade; a UI mostra o template como se valesse | parcial | **critico** | M |
| 02 | **Prévia roda em 4 s fixos**: Velocidade/Duração/BPM/Direção não respondem nela | placebo (da prévia) | ergonomia | S |
| 05 | Fader modo Velocidade é **invertido** (2,00× = metade) e reaplica a base antiga | confuso/parcial | ergonomia | M |
| 03 | SingleShot termina sozinho sem evento: célula/galeria seguem "rodando" | parcial | ergonomia | S |
| 06 | Abrir/Novo show com a aba Matrizes aberta: catálogo preso e estado do show anterior | quebrado | ergonomia | S |
| 04 | Speed Master: valor efetivo invisível na matriz; 0% congela sem aviso | confuso | ergonomia | S |
| 08 | Galeria × modal: dois editores divergentes e edição grava direto | confuso | sugestao | M |
| 09 | Trocar Tempo não converte a Duração (1000 ms vira 1 batida) | confuso | sugestao | S |
| 07 | Cores 2–4 não têm efeito com os scripts do show | placebo | sugestao | S |
| 10 | "Aplicar"/"Vincular": vínculo redundante, sem página "Matrizes", salto de 1 célula | confuso | sugestao | S |

## Verificado e OK (não reabrir sem motivo)

- `rgbmatrix.set_speed_multiplier` **chega à matriz rodando** (o palco acelera).
- `reload_matrix` **não** reinicia a fase do runtime.
- Speed Master global **responde** à matriz: 0% congela (fase parada, `running`
  true), 255 ≈ 4×; nasce em 128 (~0,99×).
- BPM muda ao vivo **para matriz já em Batidas**; BPM 0 cai em 120 (`beat_ms` 500).
- Criação é **idempotente** por grupo × script; o vínculo persiste no `.qxw`.
- Elegibilidade de grupo (`matrix`) vem do engine e acerta nos dois grupos do corpus.
- Round-trip completo dos parâmetros (`<SpeedMultiplier>`, `<Tempo>`, `<Speed
  Duration>`, `<Color>`, `<Property>`, `<RunOrder>`, `<Direction>`, `BlendMode`).
- A matriz **inicia e para** de fato; o problema é o **estado de volta** (03).
- `MatrixEditor` e galeria emitem os **mesmos comandos** nos controles que os dois
  têm (teste de UI), então um grava onde o outro lê — a divergência é de recursos.

## Achados correlatos (fora da tela, mesma família de causa)

O worker de engine da mesma rodada (`.scratch/matrizes-qa/engine.md`, worktree
`matrizes-qa-engine`) mediu o mesmo motor por outro harness; os números batem com
este mapa. Três coisas de lá que valem para a próxima correção, embora não sejam
desta tela:

- **SpeedDial da VC morto (B1)** — `packages/engine/src/vc.rs:452-456` lê
  `Function.attr("ID")`, mas o fork grava o id como **texto**
  (`Legacy.qxw:498`: `<Function …>4</Function>`). Os dials do corpus ficam com
  `functions=[]` e girar não faz nada. É o "modificador de velocidade" clássico da
  VC; hoje a VC está em quarentena no app, mas o parser segue quebrado. Fix de 1
  linha (aceitar atributo **ou** texto) — vale abrir issue quando a VC voltar.
- **`edit::rgbmatrix_set_option` grava `<BlendMode>` como filho (B6)** — o motor lê
  o **atributo** (`rgbmatrix.rs:257-262`); o CLI contorna
  (`cli/src/lib.rs:1636-1647`), mas qualquer outro chamador falha em silêncio.
  Corrigir dentro do `edit.rs` (ou recusar com erro).
- **`set_color` null na cor 0 cai no vermelho** (`rgbmatrix.rs:280-292`,
  `DEFAULT_START`) — não fica "inválida" como o tooltip promete (detalhe na 07).

## O que NÃO consegui verificar

- **App GUI/WebView real** (Tauri): não abri a janela. Os testes de UI são jsdom
  com client falso; o DnD, foco e re-render do WebView não foram exercitados.
- **Saída Art-Net num fixture físico**: medi canais pré-GM no engine e via
  `channels.values`; não validei a luz no palco nem a latência percebida.
- **Show do usuário**: usei `Legacy.qxw` + `sine.lua` (único corpus com grupo RGB).
  Matrizes multi-universo, grupos CMY-only (fallback CMY do ControlMode RGB) e
  scripts apiVersion 3 (que aceitam mais de 2 cores) não foram testados.
- **Fork QLC+ binário**: a referência é a spec `f13b` (extraída do fonte), não uma
  execução do fork.
- **Interação com MIDI/atalhos/Flash** de uma matriz (fora do escopo pedido) e
  **Size Master** (não se aplica a matriz; só EFX).
- Comportamento do **modal aberto durante troca de projeto** (se ele fecha ou não);
  testei só a galeria montada, que fica presa.

## Correção — lote UI (06/dez/2026)

Fechadas as issues de **UI**: **02** (prévia fiel ao tempo), **03 parte UI**
(`functions.list` reconcilia `running`; o evento de stop do host é do worker de
engine), **04 parte UI** (`paused`/`effective_speed` opcionais no estado, efetivo
e "congelada" na tela, hint do Speed Master), **06** (re-query na troca de
projeto e cache de matriz limpo), **07** (só cores 0–1, cor 0 nula = vermelho
padrão), **09** (trocar Tempo converte a Duração) e **10** (`freeCell` no slot do
fill, aviso de "já está", página Matrizes preferida).

Limitação registrada na 10: a página **"Matrizes" nomeada** não é criada porque
`console.add_page` não aceita nome (Rust/protocolo com o worker de engine); sem
páginas, o `set_cell` cria a página 0 no slot do fill. A prévia (02) segue sem
simular ControlMode/cor de passo — agora declarado na tela.

**#08 continua aberta** (decisão de desenho: não unir galeria e modal agora).

## Correções — lote motor/protocolo/host (06/dez/2026)

Fechadas no worktree `matrizes-fix-engine` (issues com `## Answer`):

| Issue | O que fechou |
|---|---|
| **01** | `MasterTimer::reload_matrix` sincroniza o run (`RgbMatrix::apply_edits_from`): Duração, Tempo, Fades, Ordem, Direção, Blend, ControlMode, Cores 0–2, `properties` e `steps_count` ao vivo, sem reiniciar fase/passo. |
| **05** | FaderVelocidade **acelera ao subir** (`duração = base / fator`) e recaptura a base quando os tempos mudam (`refresh_speed_base` no reload) — a Duração editada não é mais engolida, e o **recorte sobrevive a um reload não-temporal** (editar cor não volta a matriz para 1×). |
| **04** | `rgbmatrix.state` ganhou `paused` e `effective_speed` (base × Speed Master; do run quando roda). UI no branch dela. |
| **03** | **Parte host pronta**: `run_loop` compara o conjunto de funções rodando antes/depois do tick e emite `function.state` só para diferenças (SingleShot para sem clique). A reconciliação de `running` em `functions.list` e o badge da UI ficam com o worker da UI. |
| **11** | SpeedDial da VC aceita o id em **texto**; dials 9/20/23 do corpus voltam a ter 1 função e mudam a duração da matriz. |
| **12** | `edit::rgbmatrix_set_option(BlendMode)` grava o **atributo** (round-trip com `RgbMatrix::from_element`); contorno duplicado do host removido. |
| **13** | Duração 0 roda como 1 tick (20 ms) por passo, em vez de ficar muda para sempre. |
| B8 | Caracterizado e testado: `colors[0]` ausente → vermelho do Qt (`DEFAULT_START`); a UI reflete isso na issue 07. |

Harness atualizado para o comportamento corrigido: 15/15 verdes
(`cargo test --manifest-path .scratch/matrizes-qa/harness/Cargo.toml`).
Gates: `cargo test --workspace` verde (engine 199, protocol 37, cli 36+2,
artnet 32, conformance 10, app 1, viewer 6), UI 198, `tsc -b` limpo.
