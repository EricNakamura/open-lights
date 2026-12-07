# 04 · Speed Master: o valor efetivo da matriz não aparece e 0% congela sem aviso

Type: task
Status: resolved
Severity: ergonomia
Effort: S

## Relato

O Speed Master global funciona (escala a fase da matriz; 0% congela), mas a tela da
matriz mostra o **valor nominal** do template, não o efetivo. O operador vê "0,9×"
com o master em 0% — a matriz está parada no palco. Pior: mudar a Velocidade
enquanto o master está em 0 parece "não fazer nada" (fica gravado e volta quando o
master subir). O hint "50% = 1×" também não é exato: 128/255 dá ~0,995×.

Evidência:

- `packages/engine/src/mastertimer.rs:1823-1829` — a cada tick
  `matrix.speed_multiplier = base * speed_master; matrix.paused = speed_master <= 0`.
- `packages/engine/src/mastertimer.rs:171-178` — `master_speed_factor`: 0 → 0,
  255 → 4×; 128 → `4^(-2/255) ≈ 0,9945`.
- `packages/protocol/src/dispatch.rs:2291` — `rgbmatrix.state.speed_multiplier` é o
  do **template** (não multiplicado, sem `paused`).
- `ui/src/setup/functions/MatrixGallery.tsx:405` e
  `ui/src/console/modals/MatrixEditor.tsx:110` — mostram o nominal.
- `ui/src/console/bank/Bank.tsx:369-376` — o fader mostra o próprio ×;
  `ui/src/console/bank/FaderConfigModal.tsx:36-40` — hint "50% = 1×".
- Harness: `displayed_speed_is_multiplied_by_the_speed_master` — UI 0,9×, runtime
  0,9049× com o master em 128; com o master em 0 o runtime fica `paused` e a UI
  continua 0,9×. `speed_master_freezes_and_scales_a_running_matrix` — 1× 0,022125,
  4× 0,088020 (3,98×), 0% fase idêntica em 5 ticks.

## Parecer

**Veredito de Palco:** Aprovado com Ressalvas de Ergonomia.

**O que funciona bem:** o master de fato segura e solta a matriz (inclusive 0% =
freeze), e o fader tem o traço do "1×" no meio.

**Atritos de Operação:**
- **[ERGONOMIA / LENTIDAO]** O operador olha o número da matriz para decidir se o
  efeito está na velocidade certa; o número ignora o master.
- **[SUGESTAO MA3 MODERNIZADA]** Na MA3 o rate master aparece no executor; aqui um
  badge "congelada pelo Speed Master" na célula/editor resolveria o escuro do palco.

**Cenário de Teste Prático:**
1. Rode uma matriz e ponha o Speed Master em 0% (freeze).
2. Suba a Velocidade da matriz no editor de 1 para 4 — o palco não muda (correto),
   mas nada indica por quê.
3. Devolva o master a 50%: a matriz salta para 4× (era 1×) e o operador não sabia
   que a mudança estava armazenada.

## Proposta (menor conserto)

**Engine (1 campo no estado):** expor `paused` e o fator efetivo no
`rgbmatrix.state` (ex.: `effective_speed` ou `paused: bool`). O `MasterTimer` já
tem os dois no run.

**UI (se não quiser mexer no protocolo):** a bancada já tem `consoleFaders`; a
galeria/editor podem multiplicar o nominal pelo `speed_master` visível e mostrar
`paused` quando o valor for 0. É menos correto (o master pode não estar na página
visível), por isso o campo no estado é melhor.

**Copy:** trocar o hint para "50% ≈ 1×; 100% = 4×; 0% congela" e mostrar
"congelada (Speed Master 0%)" no lugar do × quando aplicável.

## Aceite

- [ ] Com o master em 0%, a galeria/editor/célula mostram "congelada/0×" (não 0,9×).
- [ ] Com o master em 50%, o valor efetivo exibido é o nominal × ~1×.
- [ ] Teste de engine: `rgbmatrix.state` reflete `paused`/efetivo com o master 0 e
      volta ao nominal quando o master retorna.

## Answer

Resolvido em 06/dez/2026 (engine + protocolo + host + UI).

- `rgbmatrix.state` ganhou **`paused: bool`** e **`effective_speed: f64`**;
  `speed_multiplier` continua a **base** editável (`schema.rs` → `dispatch.rs` →
  `matrix_state_event` no host → `packages/protocol/README.md`).
- Preenchimento em `MasterTimer::matrix_effective_speed`: do run quando a matriz
  está rodando (`paused`/`speed_multiplier` já com base × master por tick) e do
  template × Speed Master quando parada (0 com o master em 0).
- UI: `paused?`/`effective_speed?` espelhados como opcionais no membro
  `rgbmatrix.state` de `ui/src/protocol.ts`; galeria e modal mostram
  `→ N,NN× efetivo` ao lado de “Velocidade ×” (campo segue editável com a base) e
  trocam por “congelada (Speed Master 0%)” quando `paused`. Sem os campos
  (show/engine antigo) nada muda. O hint do Speed Master virou “50% ≈ 1× ·
  100% = 4× · 0% congela” (`FaderConfigModal.tsx`).
- Testes: `mastertimer::tests::matrix_effective_speed_comes_from_run_or_template`,
  `dispatch::tests::rgbmatrix_state_reports_effective_speed_and_pause`,
  `effective_speed_follows_the_speed_master` (harness) e
  `matrizes-galeria.test.tsx` (degrade sem os campos, efetivo e congelada).
- Limitação: o master é lido no fim do tick, então o efetivo reflete o tick
  anterior (a UI só precisa do próximo evento).
