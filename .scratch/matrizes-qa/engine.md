# Auditoria empírica do motor — RGBMatrix

Worktree de auditoria (`matrizes-qa-engine`). Nada de código de produção foi alterado; os testes
que produziram os números abaixo eram temporários (`packages/engine/tests/audit_matrizes.rs`,
`packages/protocol/tests/audit_matrizes_protocol.rs`) e foram removidos. Todos os números vêm de
execução real com `Legacy.qxw` + `Generic-MiniLED.qxf` + `sine.lua` (`Onda Sine Continua`).

Harness: `MasterTimer::new(workspace, defs, scripts)`, `tick(20)` (20 ms = 1 tick, 50 Hz nominal),
leitura por `universe.pre_gm_value(addr)`. Fixture 0 = endereço 0, modo 6ch
(`0 Dimmer, 1 Strobe, 2 R, 3 G, 4 B, 5 W`). Grupo 0 = 8 heads horizontais.
Matrizes usadas: `4 Sine` (dur 818, base 0.9, **Subtractive**, ControlMode Dimmer), `15 White Pulse`
(SingleShot, White), e as criadas por `edit::rgbmatrix_create` (dur 1000, Normal, Rgb, Loop).

> Detalhe que engana nas medições: `Subtractive` sobre um universo vazio escreve **0** (é a semântica
> correta — subtrai luz que não existe). Por isso a matriz `4` “não aparece” sozinha; medir canais
> com ela só faz sentido sobre uma cena base (ver §Blend).

---

## 1. Tabela parâmetro × comando × resultado medido × veredito

| # | Parâmetro | Comando / caminho | Medição (tick a 20 ms) | Veredito |
|---|---|---|---|---|
| 1 | `<SpeedMultiplier>` base | `rgbmatrix.set_speed_multiplier` | 20 ticks na matriz 4 (dur 818): fase **0,2445** (0.5) / **0,4890** (1.0) / **0,9780** (2.0). Em matriz Normal, R dos 8 heads após 10 ticks: `[225,255,211,117,30,0,44,138]` (1×) vs `[221,255,214,122,34,0,41,133]` (0.5×) vs `[232,255,203,107,23,0,52,148]` (2×) | **funciona** |
| 2 | SpeedMultiplier ao vivo | idem + `reload_matrix` | 10 ticks a 0.9 → fase 0,220049; editar p/ 2.0 + reload → fase **continua 0,220049** (não reinicia); +10 ticks → **0,709** (Δ 0,489 = 10·20/818·2) | **funciona, preserva fase** |
| 3 | Speed Master global | `console.set_fader{speed_master}` + `console.fader_value` (não existe `set_speed_master`) | master 0 → fase congelada (Δ 0 em 10 ticks, `paused=true`, saída retém o último frame, sum 3060). 128 → ×1,0054 (Δ 0,201). 255 → ×4 (Δ 0,80 em 10 ticks). base 2 × master 0,5 → 1,0027 (Δ 0,2005) | **funciona (efetivo = base × master)**; 1 tick (20 ms) de atraso |
| 4 | Speed Master = 0 | idem | congela na hora do *próximo* tick; retomar continua da mesma fase (Δ 0,08 em 5 ticks) | **funciona** |
| 5 | `rgbmatrix.state.speed_multiplier` | `query.rgbmatrix` | com base 0.9 e master 255: evento diz **0.9**, matriz rodando está em **3.6** | **reporta a base, não o efetivo** (por design do editor; sem campo “efetivo”) |
| 6 | Size Master | `console.set_fader{size_master}` + `fader_value` 0/128/255 | head0 idêntico nos três: `[0,0,225,225,225,0]`, sum 3060 | **não afeta** (matriz não recebe size master; só EFX) |
| 7 | Duração `<Speed Duration>` Tempo=Time | `function.set_speed` + reload | 10 ticks a 1000 ms → fase 0,200; mudar p/ 4000 ao vivo → +10 ticks **0,200** (nada muda; template=4000, rodando=1000). Após stop+start → 0,050 | **não responde ao vivo** (só no próximo start) |
| 8 | Duração em Batidas | `rgbmatrix.set_property{tempo:"Beats"}` + `function.set_speed` | dur 4000: BPM 120 → efetiva **2000 ms** (fase 0,100/10 ticks); 60 → **4000** (0,050); 0 → **2000** (fallback 120 BPM); 240 → **1000** (0,200) | **fórmula correta** (`dur × 60000/BPM / 1000`) |
| 9 | BPM ao vivo | `engine.set_bpm` | matriz Beats rodando: 120 → 60 mudou Δ de 0,100 p/ 0,050 no mesmo trecho | **funciona ao vivo** (assimetria com a #7) |
| 10 | `Tempo` (Time↔Beats) ao vivo | `rgbmatrix.set_property{name:"tempo"}` | template=Beats, rodando=Time; Δ continuou 0,050 | **não responde ao vivo** |
| 11 | Propriedade do script (`resolution`) | `rgbmatrix.set_property` | 16→4: saída idêntica no rodando (`steps_count` 16 vs template 4); **o preview mudou**; após restart `steps_count=4` | **não responde ao vivo** (preview sim) |
| 12 | Propriedade inexistente (`bpm`) | `rgbmatrix.set_property` | grava `<Property Name="bpm">`, saída intacta, nenhum erro | **aceita e ignora em silêncio** |
| 13 | `set_color` 0 | `rgbmatrix.set_color` | branca→R,G,B=218; vermelha→R 218, G=B=0; azul→B 218; **`argb:null`→R 218 (vermelho Qt)** | **entra na saída**; `null` cai no vermelho padrão do fork, não em branco |
| 14 | `set_color` 1 (fim) | idem | resolution 2: passo 1 = branco (218,218,218), passo 0 = vermelho (218,0,0) | **funciona** (interpolação por passo) |
| 15 | `set_color` 2–4 | idem | verde/azul/vermelho gravados e devolvidos no `state`, **4 frames idênticos** (218,218,218) | **não afeta** (motor só lê `colors[0]`/`colors[1]`) |
| 16 | Cor ao vivo | `rgbmatrix.set_color` + reload | branca→vermelha no rodando: saída **igual**; após restart R=218 | **não responde ao vivo** |
| 17 | `BlendMode` com sobreposição | atributo `BlendMode` (via `rgbmatrix.set_option` o CLI troca o atributo) | cena base dimmer 255 + matriz Dimmer cinza 218: Normal **255**, Additive **255** (satura), Subtractive **37** (255−218), Mask **218** (=255·218/255); Subtractive sem base **0** | **funciona e importa** |
| 18 | `RunOrder` Loop / PingPong | `rgbmatrix.set_option` | Loop: 1,2,3,0,1,2,3,0…; PingPong: 1,2,3,2,1,0,1,2,3,2 | **funciona** |
| 19 | `RunOrder` SingleShot | idem | 1,2,3 e para (running=false no tick seguinte); matriz 15 parou no tick **371** (~7,4 s = 16×465 ms), canais→**0** (fade-out 20 ms), `is_running=false` | **funciona, limpa o estado** |
| 20 | `Direction` Backward | `rgbmatrix.set_option` | Loop backward: passos [2,1,0,3,2,1] (começa no último) | **funciona** |
| 21 | `ControlMode` | `rgbmatrix.set_option` | Rgb→ch2/3/4=218; White→ch5=218; Dimmer→ch0=218; Shutter→ch1=218; **Amber/UV→nada** | **mapeamento correto**; Amber/UV não existem na fixture 6ch |
| 22 | Cores por head | — | 8 heads com valores distintos: 225/255/211/117/30/0/44/… | **funciona** (mapa (y,x) → head) |
| 23 | `rgbmatrix.preview` | `rgbmatrix.preview` | fase 0 vs 0.5 → frames diferentes; **SpeedMultiplier 4.0 → frame idêntico**; `is_running=false`, canais intocados; `step` 0 vs 15 muda o frame quando há cor 1 | **reflete o template; ignora velocidade por design; não cria matriz** |
| 24 | Duração = 0 | `function.set_speed{duration:0}` | start ok, `running=true`, fase 0, **nada escrito** (sum 0) para sempre | **silenciosamente sem saída** (nem erro) |
| 25 | Fader de Velocidade por função (console) | `console.set_fader{speed}` + `fader_value` | 128→192 (o comentário diz 2×): dur 1000→**2000**, Δ fase 0,11/10 ticks (**metade**); mudar `function.set_speed` p/ 5000 e voltar o fader a 128 → dur **1000** | **funciona, mas invertido** (sobe = desacelera) e a base do fader fica velha |
| 26 | SpeedDial da VC (dial 9 “Sine” → matriz 4) | `widget.set_value` → `vc_speeddial_set_value` | dials 9/20/23 parseados com **`functions=[]`**; girar 818→409 ms → Δ fase **0,220049 → 0,220049** (nenhuma mudança) | **morto: não afeta nada** |

---

## 2. Bugs (causa provável e menor conserto)

### B1 — Todo SpeedDial da VC perde a ligação com a função (o “modificador de velocidade” não responde)

`packages/engine/src/vc.rs:452-456` exige `<Function ID="…">`, mas o fork/QLC+ grava o id como
**texto**: `<Function FadeIn="0" FadeOut="0" Duration="6">4</Function>` (`Legacy.qxw:498`).
`function.attr("ID")?` devolve `None` e o membro é descartado. Bias/slider usam atributo
(`<Function ID="17"/>`) — por isso o SpeedDial é o único quebrado.

Evidência: dials 9/20/23 → `functions=[]`; `vc_speeddial_set_value(9, 409)` na matriz 4 rodando
não muda nada (Δ fase 0,220049 antes e depois).

Menor conserto (engine): aceitar as duas formas —
`function.attr("ID").and_then(|v| v.parse().ok()).or_else(|| function.text().trim().parse().ok())?`
(`parse_speed_dial`). Teste: `<SpeedDial><Function …>4</Function></SpeedDial>` → `functions[0].function == 4`
e `Legacy.qxw` → `dial 9.functions.len() == 1`.

### B2 — `reload_matrix` só troca o template: as edições do SETUP não chegam à matriz rodando

`packages/engine/src/mastertimer.rs:2309-2314` substitui `matrix_defs[id]`; a instância em
`running` é um **clone** (`prepare_and_push` :1913-1922) e `RgbMatrix::write`
(`packages/engine/src/rgbmatrix.rs:610-666`) lê `self.duration`, `self.tempo`, `self.step_color` e as
propriedades do próprio script. O único campo ressincronizado por tick é `speed_multiplier`
(`mastertimer.rs:1823-1830`) — por isso **velocidade responde e o resto não**.

Evidência: dur 1000→4000 ao vivo → Δ fase 0,200 (inalterado) e 0,050 após reiniciar; cor
branca→vermelha ao vivo → frames idênticos, R=218 só após restart; `resolution` 16→4 → `steps_count`
16 no rodando, 4 no template; `Tempo` Time→Beats → rodando fica Time.

Menor conserto (engine, ~15 linhas): em `reload_matrix`, depois de inserir o template, para a
entrada `running` com o mesmo id copiar os campos “estáticos” (duration, tempo, colors + `delta`,
blend_mode, control_mode, run_order, backward) e reaplicar `properties` no script da instância +
`refresh_steps_count(size)` — **sem** tocar em `phase`/`step_index`/`elapsed`/`time_total` (não
chamar `initialize_direction`). É o mesmo conjunto que `apply_speed_dial` (:2177-2243) já faz para
duração/fades; estender para o restante deixa os dois caminhos coerentes.

### B3 — O preview da tela Matrizes ignora Velocidade/Duração/Tempo (o operador não vê a velocidade)

`rgbmatrix.preview` → `preview_matrix` (`mastertimer.rs:2411-2434`) → `preview_map`
(`rgbmatrix.rs:390-404`) recebem só `phase`; e a galeria avança a fase em passo **fixo**
`0.03 a cada 120 ms` (`ui/src/setup/functions/MatrixGallery.tsx:132-140`), um ciclo a cada 4 s,
independente de `duration`, `speed_multiplier`, `tempo` e BPM.

Evidência: preview com multiplier 4.0 → frame idêntico ao de 1.0; o campo “Velocidade ×” da galeria
nunca muda o preview.

Menor conserto (UI, 1 linha de cálculo): na galeria, `phase += 120 * speed_multiplier /
effective_duration_ms` (com `tempo == Beats` usando `duration/1000 * 60000/BPM`, fallback 500 ms).
Opcional (engine): `preview_matrix` devolver também a duração efetiva para a UI não refazer a conta.

### B4 — Fader de Velocidade por função está invertido (sobe = desacelera)

`mastertimer.rs:1536-1542` faz `duration = base.duration × speed_factor(value)`, enquanto
`speed_factor` (`:166-169`) documenta 192 = 2× e o `Speed Master` (`:172-178`) multiplica a
**velocidade**. Medido: fader 128→192 levou dur 1000→2000 e a fase rodou **à metade** (Δ 0,11 vs
0,20 em 10 ticks). O teste existente (`console_speed_fader_scales_scene_times`, mastertimer.rs:2870-2895)
fixa o comportamento atual (2000→4000 para “2×”), então o conserto muda esse teste de propósito.

Menor conserto: dividir (`scale(value) = base/factor`) ou inverter o `speed_factor`; alinhar o teste.

### B5 — Base de velocidade “congelada” sobrescreve uma duração editada depois

`speed_base` é capturado na construção dos faders (`mastertimer.rs:124-143`) e o `reload_console_faders`
(:1436-1464) só preserva `value`/`touched`. Medido: `function.set_speed` para 5000 → mover o fader
de volta a 128 → duração volta a **1000** (a base velha).

Menor conserto: em `reload_console_faders`, recapturar `speed_base` do template atual (e reaplicar o
valor do fader sobre a base nova).

### B6 — `edit::rgbmatrix_set_option(.., "BlendMode", ..)` grava um filho que o motor ignora

`edit.rs:2349-2409` cria `<BlendMode>` como filho; `RgbMatrix::from_element` lê o **atributo**
(`rgbmatrix.rs:257-262`). O CLI contorna (`cli/src/lib.rs:1636-1647`), então o protocolo está certo —
mas qualquer outro chamador (teste, futura tela) falha em silêncio. Foi o que aconteceu na primeira
rodada desta auditoria (4 blends → todos Normal).

Menor conserto: dentro de `rgbmatrix_set_option`, tratar `BlendMode` como atributo (ou devolver
`EditError::Invalid("use set_attr")`).

### B7 — Cores 2–4 são expostas e não fazem nada

`calculate_color_delta` usa só `colors[1]` (`rgbmatrix.rs:416-427`); `colors[2..4]` são parseadas e
devolvidas no `state`. Medido: cores 2/3/4 em verde/azul/vermelho → 4 frames idênticos.
Provável fidelidade ao fork (upstream também só usa início/fim). Menor conserto: **UI** — mostrar só
cores 0 e 1 (ou rotular 2–4 como “não usadas pelo motor”).

### B8 — `set_color(null)` na cor 0 cai no vermelho padrão, não em “sem cor”

`rgbmatrix.rs:47`/`281`/`369`: `colors[0]` ausente → `DEFAULT_START = (255,0,0)`.
Medido: remover a cor 0 (branca) → R 218, G=B=0. A UI pinta `null` como preto. Menor conserto: UI
exibe uma amostra vermelha/padrão quando `argb == null` no índice 0 (ou escolher explicitamente a
cor padrão ao remover).

### B9 — Duração 0 roda sem renderizar nada

`rgbmatrix.rs:616-619` devolve `true` sem fase nem render. Medido: `running=true`, sum 0, fase 0,
para sempre. Menor conserto: UI já limita `min=0`; se 0 for inválido, `min=20` no campo Duração (ou
engine tratar 0 como 20 ms).

### B10 — `rgbmatrix.state` não devolve a velocidade efetiva

`matrix_state_event` usa `matrix_template` (`cli/src/lib.rs:3513`), então a UI vê a base (0.9) e não
base×master (3.6). Se a bancada deve mostrar o efetivo, adicionar `speed_multiplier_effective:
Option<f64>` no evento (engine: `running_matrix(id).speed_multiplier`).

### Observações que **não** são bug

- Size Master não afeta matriz: os scripts de `testdata` não têm parâmetro de tamanho; nenhuma
  informação é perdida. O rótulo “global” é que engana.
- `BlendMode::Subtractive` sobre universo vazio = 0, e `Normal`/HTP mantém 255 sobre uma cena em
  255 (o maior vence). É o blend do fork.
- Certo atraso de 1 tick (20 ms) para qualquer coisa vinda dos faders do console: `run_console_faders`
  roda depois de `timer_tick_functions` (`mastertimer.rs:1780-1793`).

---

## 3. Regressões de teste que deveriam existir

Engine (`packages/engine`):

1. `speed_dial_binds_function_by_text` — `<SpeedDial><Function …>4</Function></SpeedDial>`;
   `dial.functions[0].function == 4`; `Legacy.qxw` → dial 9 tem 1 função. (falha hoje)
2. `speed_dial_scales_running_matrix` — matriz 4 rodando, `vc_speeddial_set_value(9, 409)` → Δ fase
   dobra (0,02→0,04 por tick). (falha hoje)
3. `speed_master_zero_freezes_and_resumes_without_phase_reset` — master 0 por 10 ticks: fase e canais
   constantes; voltar a 128: fase continua (sem reset) e Δ volta ao nominal. (passa hoje)
4. `speed_master_is_base_times_master` — base 2 × master 64 → Δ ≈ 10·20/1000·2·0,5.
5. `speed_fader_2x_halves_duration` — `console_fader_value(0,192)` em matriz 1000 ms → dur 500 e Δ
   fase dobra. (falha hoje — hoje vai a 2000)
6. `speed_fader_refreshes_base_after_duration_edit` — `function.set_speed(dur=5000)` + fader a 128 →
   dur 5000. (falha hoje)
7. `reload_matrix_applies_duration_to_running` — dur 1000→4000 com a matriz rodando: fase **não
   reinicia** e o Δ passa a 0,05/10 ticks. (falha hoje)
8. `reload_matrix_applies_tempo_to_running` — Time→Beats ao vivo → dur efetiva = dur·60000/BPM.
   (falha hoje)
9. `reload_matrix_applies_colors_to_running` — cor 0 branca→vermelha ao vivo → R≠0, G=B=0 sem restart.
   (falha hoje)
10. `reload_matrix_applies_script_properties_to_running` — `resolution` 16→4 → `steps_count` do rodando
    = 4 e o mapa muda. (falha hoje)
11. `beats_tempo_duration_formula` — dur 4000 a 120/60/0/240 BPM → 2000/4000/2000/1000 ms.
12. `bpm_live_changes_beats_matrix_rate` — 120→60 muda o Δ no meio da execução.
13. `single_shot_matrix_stops_and_clears` — matriz 15: para em ≈16×dur, `is_running=false`, canais 0.
14. `run_order_loop_pingpong_backward` — sequências de `step_index` das três ordens + Backward.
15. `blend_modes_over_base_scene` — base 255 + matriz cinza 218 → Normal 255 / Additive 255 /
    Subtractive 37 / Mask 218; Subtractive sem base → 0.
16. `control_mode_channel_map` — Rgb→R,G,B; White→W; Dimmer→Dimmer; Shutter→Strobe; Amber/UV→nada.
17. `color0_removed_falls_back_to_qt_red` — `set_color(0, None)` → R 218 (caracterização + comentário).
18. `colors_2_to_4_do_not_change_map` — caracterização (ou remover da UI).
19. `preview_ignores_speed_multiplier` — preview com 1× e 4× → mesmo `pixels`.
20. `preview_reflects_edited_properties` — `resolution` muda → `pixels` do preview mudam.
21. `zero_duration_matrix_writes_nothing` — caracterização (ou passar a rejeitar dur 0).
22. `rgbmatrix_set_option_blend_mode_sets_attribute` — `from_element` do resultado tem o blend pedido
    (hoje falha: vira filho).

Protocolo (`packages/protocol`):

23. `matrix_state_reports_base_speed_multiplier` — `query.rgbmatrix` com Speed Master em 255 devolve
    0.9 (base), e `speed_multiplier_effective` (se B10 for feito) devolve 3.6.
24. `rgbmatrix_set_speed_multiplier_applies_live` — dispatch + edit do host + reload → Δ fase dobra, fase
    preservada.

UI (vitest, `ui/src/setup/functions/matrizes-galeria.test.tsx`):

25. `preview_phase_follows_speed` — com `speed_multiplier` 2× e dur 1000, a fase enviada avança 0,24
    por 120 ms (hoje avança 0,03 fixo).
26. `only_colors_0_and_1_are_editable` (se B7 for resolvido na UI).

---

## 4. O que não foi possível provar

- **Relógio real**: a fase usa `TICK_MS = 20` nominal (`rgbmatrix.rs:629`), não o `elapsed_ms` medido;
  jitter/atraso do loop real (Art-Net, UI) não foi exercitado.
- **Amber/UV/CMY e fixtures multi-head**: o `testdata` só tem `Generic-MiniLED` 6ch de 1 head e a
  "Generic Smoke". O ramo Amber/UV e o fallback CMY (`rgbmatrix.rs:793-841`) só foram provados como
  “nenhum canal → nenhuma saída”.
- **Grupo com Y > 1 / script que use `height` > 1** e scripts com Pan/Tilt: nenhum script do corpus
  usa essas dimensões.
- **Saída de verdade** (pós-GM, blackout, Art-Net, GM em `Limit`/`AllChannels` com matriz): medido em
  `pre_gm_value`, não no patch de saída.
- **Tela no navegador**: o B3 é leitura de código (`MatrixGallery.tsx:132-140`) + medição de
  `preview_map`; não rodei a UI.
- **`set_speed_master`**: não existe API pública; os masters só se movem por fader do console
  (`console.fader_value`), e foi assim que testei.
- **Ciclo de vida em flash / `post_run` com `GlobalTransition > 0`** numa matriz — fora do escopo.
- **Round-trip do `.qxw`** após cada `rgbmatrix_set_*` (ordem das tags, `R5`) — não auditado aqui.
