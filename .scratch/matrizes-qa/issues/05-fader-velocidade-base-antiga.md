# 05 · Fader modo Velocidade é invertido (2,00× = metade da velocidade) e reaplica a base antiga sobre a Duração editada

Type: task
Status: needs-triage
Severity: ergonomia
Effort: M

## Relato

Duas coisas no fader de bancada no modo **Velocidade** (por função):

1. **É invertido.** Subir o fader para 192 mostra `2.00×` no fader, mas grava
   `duration × 2` — a matriz passa a levar o dobro do tempo, ou seja, **metade** da
   velocidade. O Speed Master (global) faz o contrário (255 ≈ 4× mais rápido), então
   os dois "velocidade" falam línguas opostas. O hint "Escala o fade/tempo da cena
   ou matriz (0,25× a 4×)" não deixa claro se o × é de tempo ou de velocidade.
2. **Reaplica a base velha.** A "base" (tempos originais) é capturada uma vez,
   quando o fader é carregado; qualquer movimento grava `base × fator`. Se o
   operador editar a Duração na galeria/modal enquanto o fader existe, o próximo
   toque no fader **descarta a edição** e volta para a base antiga — silenciosamente.

Evidência:

- `packages/engine/src/mastertimer.rs:166-169` — `speed_factor`: 0 = 0,25×,
  128 = 1×, 192 = 2,00×, 255 ≈ 3,94× (aplicado ao **tempo**, não à velocidade).
- `packages/engine/src/mastertimer.rs:1536-1568` — `apply_speed_factor` faz
  `duration = base × fator` (2× ⇒ dobro do tempo ⇒ metade da velocidade).
- `packages/engine/src/mastertimer.rs:119-138` — `SpeedBase` capturada em
  `console_faders_from_workspace` (load/`reload_console_faders`).
- `packages/engine/src/mastertimer.rs:1440-1460` — o reload preserva o fader e
  **não** recaptura a base.
- `packages/engine/src/mastertimer.rs:1536-1568` — `apply_speed_factor` escreve
  `base × fator` no `matrix_defs` e no run.
- Harness: `per_function_speed_fader_clobbers_a_later_duration_edit` — fader 192
  (rotulado 2,00×) leva 818 → **1636 ms** (metade da velocidade); editar para
  **400**; mover o fader para 193 → volta a **1654** (base 818 reaplicada).
- Corroboração independente: `.scratch/matrizes-qa/engine.md` B4 (mesma medição:
  128→192 leva 1000→2000 ms e a fase anda à metade).

Agrava a confusão: existem **duas** velocidades para a mesma matriz — o "Velocidade
×" (multiplica a fase, `rgbmatrix.set_speed_multiplier`, para cima = acelera) e o
fader Velocidade (multiplica a duração, para cima = desacelera). O curso inteiro
é invertido: no **fundo** (0) a duração vira ×0,25 (4× **mais rápido**) e no
**topo** (255) vira ×~3,94 (~4× **mais lento**); 0 não congela.

## Parecer

**Veredito de Palco:** Aprovado com Ressalvas de Ergonomia.

**O que funciona bem:** o fader é útil para "esticar" a matriz sem editar a função;
0,25×–4× é uma faixa musical.

**Atritos de Operação:**
- **[ERGONOMIA / LENTIDAO]** Subir o fader "2,00×" para acelerar a matriz a deixa
  mais lenta; o operador corrige no sentido errado e o refrão passa.
- **[ERGONOMIA / LENTIDAO]** O operador ajusta a duração no editor, toca o fader e
  o ajuste evapora; ele não tem como saber que a base era velha.
- **[SUGESTAO MA3 MODERNIZADA]** Dois knobs de "velocidade" para o mesmo executor
  é o tipo de ambiguidade que a MA3 evita (rate master + speed do phaser têm papéis
  claros). Aqui o fader deveria ser o master de rate (fase), não a duração.

**Cenário de Teste Prático:**
1. Atribua um fader Velocidade a uma matriz e suba até `2.00×` (192).
2. A matriz fica **mais lenta** (818 → 1636 ms), ao contrário do número.
3. Vá à galeria e mude a Duração para 400 ms.
4. Mexa o fader um tico: a matriz volta para ~1650 ms (base 818 × 2).

## Proposta (menor conserto)

**Engine, dois pontos pequenos:**

1. **Direção:** dividir pela `speed_factor` em vez de multiplicar
   (`apply_speed_factor`: `duration = base / factor`) — ou inverter o mapa do
   fader. Alinha o número do fader com a velocidade e com o Speed Master. O teste
   `console_speed_fader_scales_scene_times` (que hoje fixa `2× = dobro do tempo`)
   muda de propósito.
2. **Base:** ao mudar os tempos da função (`reload_matrix`/`function_set_speed`),
   recapturar a base de cada fader `Speed` daquele id:
   `base = round(novo_tempo × fator_atual)` (com o mapa já corrigido). O movimento
   seguinte parte do valor editado.

**Alternativa (mais coerente, M):** o fader Velocidade de matriz escala
`speed_multiplier` (fase) em vez da duração; os dois controles falam a mesma
língua e o fader deixa de competir com a Duração.

## Aceite

- [ ] Subir o fader para `2,00×` acelera a matriz ~2× (fase dobra; duração cai à
      metade), igual ao Speed Master.
- [ ] Editar a Duração com um fader Velocidade em 2× e depois mover o fader não
      volta ao valor antigo (teste de engine: 400 → 800 com 2×, não 1636).
- [ ] `reload_console_faders`/reabrir o show recaptura a base do XML atual.
- [ ] (Se a alternativa) o fader Velocidade de matriz muda a fase, não a duração, e
      o hint reflete isso.

## Answer

Resolvido em 06/dez/2026.

- **Direção**: `apply_speed_factor` agora divide o tempo pelo fator
  (`duração = base / factor`; o mapa do `speed_factor` virou × de **velocidade**).
  Fader em 192 (2×) acelera: 818 → 409 ms; em 64 (0,5×) desacelera: 818 → 1636.
  O teste `console_speed_fader_scales_scene_times` foi atualizado de propósito
  (fixava o comportamento antigo).
- **Base**: novo `MasterTimer::refresh_speed_base(id)`, chamado no
  `reload_matrix`/`reload_scene` (cobre `function.set_speed`), recaptura
  `base = round(tempo_novo × fator_atual)` de cada fader `Speed` do id sem perder
  `value`/`touched`. Editar a Duração para 400 com o fader em 2× e movê-lo dá
  ~400 (não 1636); a base também é recapturada no reload do show.
- Testes: `speed_fader_2x_halves_duration`,
  `speed_fader_refreshes_base_after_duration_edit` e o harness
  `per_function_speed_fader_accelerates_and_refreshes_base`.
- Limitação **resolvida na integração**: `refresh_speed_base` passou a capturar a
  base **sem** o recorte (`base = tempo editado`) e a **reaplicar** o recorte no
  template/run quando o fader foi movido (`touched > 0`); editar só a cor mantém
  a matriz em 2× (409 ms), e devolver o fader a 1× parte de 818, não da base
  recortada. Teste: `speed_fader_trim_survives_non_temporal_reload`.
