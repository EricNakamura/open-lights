# 01 · Matriz rodando ignora tudo menos a Velocidade (e a UI mostra o valor já aplicado)

Type: task
Status: needs-triage
Severity: critico
Effort: M

## Relato

Com a matriz **rodando**, todo `rgbmatrix.set_*` / `function.set_speed` grava no
template e reemite `rgbmatrix.state` do template — a UI mostra o novo valor como se
estivesse valendo, mas o runtime é um `clone()` feito no start e **só** recebe
`speed_multiplier`/`paused` a cada tick. Na prática, ao vivo, **mudar Modo, Ordem,
Blend, Direção, Cores 0–1, Propriedades, Duração, FadeIn/FadeOut e Tempo não faz
nada** até parar e iniciar de novo. A única exceção é Velocidade.

Cadeia:

- `apps/cli/src/lib.rs:1625-1634` (e `1436-1445`, `1636-1656`, `1616-1624`) —
  todo edit faz `timer.reload_matrix(elemento, scripts)` + `matrix_state_event`.
- `packages/engine/src/mastertimer.rs:2309-2313` — `reload_matrix` troca só
  `matrix_defs` (template); não toca em `self.running`.
- `packages/engine/src/mastertimer.rs:1913-1922` — o runtime é
  `template.clone()` no `start`.
- `packages/engine/src/mastertimer.rs:1823-1829` — por tick só
  `matrix.speed_multiplier = base * speed_master; matrix.paused = speed_master <= 0`.
- `packages/engine/src/rgbmatrix.rs:610-666` — `write()` usa `duration`, `tempo`,
  `run_order`, `speed_multiplier`, `paused`, `colors/step_color` **do próprio run**;
  `control_mode`/`blend_mode` idem em `channel_value_lists` (`:770-843`) e
  `update_map_channels` (`:731`).
- `apps/cli/src/lib.rs:3478-3482` — o `rgbmatrix.state` é montado de
  `timer.matrix_template(id)`, nunca do runtime.

Reprodução (WS real, cópia do `Legacy.qxw` em `/tmp`):

1. `function.set_status {id:8, running}`; `subscribe {channels:[0], 25 Hz}`.
2. O canal branco (5) anima (spread 251 em 700 ms).
3. `rgbmatrix.set_option {id:8, ControlMode:"Dimmer"}` com a matriz rodando →
   `rgbmatrix.state` responde `control_mode:"dimmer"`.
4. Em 700 ms o **branco continua animando** (spread 34) e o dimmer fica **0**.
5. `stopped` + `running` → dimmer 254 / branco 225 (o modo novo só vale no start).

Medido no harness (`.scratch/matrizes-qa/harness/tests/matrices.rs`):
`duration_edit_does_not_reach_the_running_matrix` (template 100 ms, runtime 818 ms),
`tempo_and_beats_edit_do_not_reach_the_running_matrix`,
`performance_options_do_not_reach_the_running_matrix` (runtime `Loop`/Forward/sem
cor 1/resolution 12; template `PingPong`/Backward/`0xFFFF0000`/24),
`properties_only_reach_the_template`.

O que o engine **faz** ao vivo (não é o problema): Velocidade chega ao runtime
(Δfase 0,022005 → 0,073350 com 3×), `reload_matrix` **não** reinicia a fase
(0,220049 → 0,256724) e BPM muda ao vivo se a matriz já está em Batidas (120 → 240
dobra a fase; 0 cai em 120).

## Parecer

**Veredito de Palco:** Risco de Acidente ao Vivo.

**O que funciona bem:** a Velocidade responde no palco e o BPM em Batidas é vivo;
o reload preserva a fase.

**Atritos de Operação:**
- **[CRITICO - SHOWSTOPPER]** O operador muda o Modo/Ordem/Cor e a tela confirma;
  o palco continua no estado antigo. Num single-shot que devia terminar num hit, a
  matriz segue em loop — e o operador acha que já parou.
- **[ERGONOMIA / LENTIDAO]** Descobrir que precisa parar/iniciar no meio da música
  (e perder a fase) é inaceitável para ajuste de look ao vivo.

**Cenário de Teste Prático:**
1. Rode uma matriz colorida em loop.
2. Troque o Modo para White, a Ordem para SingleShot e a cor 0 para âmbar, sem
   parar.
3. Confira o palco: nada muda (a UI mostra tudo mudado).
4. Pare e inicie: aí sim. Repita com a matriz em Batidas e mude Duração/Tempo.

## Proposta (menor conserto)

**Engine (`mastertimer::reload_matrix`).** Depois de inserir o template novo, se o
id está em `self.running` como `RgbMatrix`, copie para o run os campos editáveis
sem resetar o motor: `fade_in`, `fade_out`, `duration`, `tempo`, `run_order`,
`backward`, `blend_mode`, `control_mode`, `colors`, `properties` e recarregue o
`script` (reaplicando as `properties`). Preserve `phase`, `step_index`, `elapsed`,
`map`, `faders`, `intensity` e `time_total`. É o mesmo gesto do
`apply_speed_factor` (`:1536-1568`), que já atualiza template **e** run.

**Host/UI.** Nada obrigatório. Se preferir não mexer no run, a UI precisa marcar
"vale no próximo start" nos controles — mas isso é pior para o busk.

## Aceite

- [ ] Com a matriz rodando, cada um destes muda a saída no tick seguinte (sem
      parar): Modo, Ordem, Blend, Direção, Cor 0/1, Propriedade, Duração e
      FadeIn/FadeOut (e Tempo continua valendo no próximo start ou é aplicado).
- [ ] A fase **não** reinicia e o passo não salta ao editar (comparar `phase()`
      antes/depois no harness).
- [ ] `rgbmatrix.state` continua devolvendo o template (fonte da UI) e o runtime
      fica igual ao template para esses campos.
- [ ] Teste de engine novo cobre os 8 campos acima com a matriz rodando; o WS do
      `ControlMode` (branco→dimmer) muda a saída sem restart.

## Answer

Resolvido em 06/dez/2026.

- `MasterTimer::reload_matrix` agora, depois de trocar o template, sincroniza o
  run quando o id está em `running` como `RgbMatrix`:
  `RgbMatrix::apply_edits_from` copia `fade_in`, `fade_out`, `duration`,
  `tempo`, `run_order`, `backward`, `blend_mode`, `control_mode`, `colors[0..]`
  (e recalcula `delta`/`step_color` como o start), reaplica as `properties` no
  script da instância e faz `refresh_steps_count` pelo tamanho do grupo.
  `phase`, `step_index`, `elapsed` e `time_total` **não** mudam
  (`initialize_direction` não é chamado). `speed_multiplier`/`paused` seguem por
  tick (base × Speed Master).
- Testes: `mastertimer::tests::reload_matrix_applies_edits_to_the_running_matrix`
  (Duração/Fades/Tempo↔Batidas/Ordem/Direção/Modo/Cor 0/`resolution` ao vivo,
  fase e passo preservados), `rgbmatrix::tests::apply_edits_from_keeps_engine_state`
  e os testes 2/3/4/10 do harness atualizados para o comportamento novo.
- `rgbmatrix.state` continua saindo do template (fonte da UI) e o run fica igual
  a ele nesses campos — menos as nuances de escala do fader de velocidade (05).
