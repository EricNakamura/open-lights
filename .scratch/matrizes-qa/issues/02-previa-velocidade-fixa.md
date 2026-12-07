# 02 · A prévia da matriz roda em 4 s fixos: Velocidade, Duração, BPM e Direção não respondem nela

Type: task
Status: resolved
Severity: ergonomia
Effort: S

## Relato

A prévia (galeria do SETUP e modal do SHOW) **não usa o tempo da matriz**. O
cliente soma `0.03` à fase a cada `120 ms` — uma volta em 4 s, sempre — e o engine
só renderiza a fase que o cliente mandar. Resultado: mexer em **Velocidade**,
**Duração**, **Tempo/Batidas** ou **BPM** não muda nada no canvas; a única coisa
que muda é a velocidade no palco. É a causa direta do relato "o modificador de
velocidade não responde" (no SETUP o operador julga pela prévia).

Evidência:

- `ui/src/setup/functions/MatrixGallery.tsx:131-140` — `phase + 0.03` por 120 ms.
- `ui/src/console/modals/MatrixEditor.tsx:36-45` — idem.
- `packages/engine/src/mastertimer.rs:2411-2433` — `preview_matrix(id, phase, step)`
  recebe a fase pronta; `duration`/`tempo`/`bpm`/`speed_multiplier` não entram.
- `packages/engine/src/rgbmatrix.rs:390-404` — `preview_map` escolhe **um** passo
  (`step`), não a cor do instante; a galeria não manda `step`, então o preview do
  loop mostra sempre o passo 0 (a cor 1/“end” nunca aparece, e Direção Backward
  só troca a cor inicial).
- `packages/engine/src/rgbmatrix.rs:770-843` — o preview também ignora
  `ControlMode`: uma matriz em White/Dimmer é desenhada colorida.
- Teste de UI (client falso): com `speed_multiplier: 8` e `duration: 200`, os
  previews enviados em 3 ticks foram `phase 0.03, 0.06, 0.09` — o passo continua
  `0.03` por 120 ms.

Reprodução:

1. SETUP › Funções › Matrizes, escolha uma matriz existente (par grupo×script).
2. Deixe "Animar" e mude **Velocidade** de 1 para 4 (ou Duração 1000 → 200).
3. O canvas continua no mesmo ritmo de 4 s por volta.
4. Rode no palco: a matriz acelera. A prévia mente.

## Parecer

**Veredito de Palco:** Aprovado com Ressalvas de Ergonomia.

**O que funciona bem:** play/pause, fase arrastável e o desenho do mapa do script
são úteis; a forma (o padrão) está correta.

**Atritos de Operação:**
- **[ERGONOMIA / LENTIDAO]** O único feedback de um ajuste de velocidade em pre-
  produção não responde — o operador conclui que o recurso está quebrado (e está,
  na prévia).
- **[SUGESTAO MA3 MODERNIZADA]** A prévia deveria ser um "executor de teste" fiel:
  a mesma fase/tick do palco, mesmo que desacelerada por um fator declarado.

**Cenário de Teste Prático:**
1. Abra a galeria com uma matriz de 12 passos, 818 ms, SpeedMultiplier 1.
2. Arraste Velocidade para 4× e observe 5 s de prévia.
3. Compare com o palco rodando a mesma matriz. Hoje: prévia igual, palco 4×.

## Proposta (menor conserto)

**UI (galeria + modal), o menor diff:** calcular o passo da prévia a partir do
estado já disponível:

```
effective_ms = tempo === "Beats"
  ? max(1, Math.round(duration / 1000 * (60000 / (bpm || 120))))
  : max(1, duration)                       // duration==0 → sem animação
phase += (120 / effective_ms) * speed_multiplier
```

`bpm` já está no store (`state.bpm`), `duration`/`tempo`/`speed_multiplier` vêm do
`rgbmatrix.state`. Clampar o passo (ex.: 0..0.25) para não pular passos.

**Copy honesta (barato e resolve a mentira):** rotular o bloco como "prévia do
mapa do script" e um subtítulo "cor/tempo do palco podem diferir; a cor de passo
e o ControlMode não aparecem aqui". Ideal: passar `step` com o passo do instante
no futuro (o engine já aceita).

## Aceite

- [ ] Mudar Velocidade 1→4 na galeria multiplica a prévia por ~4 (teste de UI com
      timers falsos: o passo enviado passa a ~0.12 por 120 ms).
- [ ] Mudar Duração (Time) ou BPM (Beats) muda o ritmo da prévia.
- [ ] Duração 0 não anima (ou o controle fica desabilitado com explicação).
- [ ] A tela diz que a prévia é o mapa do script e que ControlMode/cor de passo
      não são simulados.

## Answer

Galeria e modal calculam o passo pelo tempo efetivo (`ui/src/console/matrixPreview.ts`):
`effective_ms` = Batidas `max(1, round(duration/1000 × 60000/(BPM||120)))` ou Tempo
`max(1, duration)`, passo = `(120/effective_ms) × speed_multiplier` clampado em
0,25. O timer lê o snapshot do store, então Velocidade/Duração/Tempo/BPM reagem no
tick seguinte; Duração 0 não envia preview e a tela avisa "prévia parada". BPM só
aparece em Batidas e o canvas ganhou a copy "prévia do mapa do script ·
ControlMode e cor de passo não são simulados".

Testes em `ui/src/setup/functions/matrizes-galeria.test.tsx` com timers falsos:
1000 ms → 0,12/tick; 2× → 0,24; 1 batida a 120 BPM → 0,24; a 240 BPM → clamp
0,25; Duração 0 → nenhum preview novo. Limitação: o engine ainda desenha um passo
do script (não a cor do instante) e ignora ControlMode — agora declarado na tela.
