# 07 · Cores 2–4 não têm efeito com os scripts do show (só 0→1 interpola)

Type: task
Status: resolved
Severity: sugestao
Effort: S

## Relato

A galeria e o modal oferecem **5 cores** (0–4). O motor guarda todas, mas a
animação só usa `colors[0]` (inicial) e `colors[1]` (final): o delta é
`colors[1] - colors[0]` e o passo interpola entre as duas. `colors[2..4]` nunca
entram no render com os scripts do show (apiVersion 2, `acceptColors() = 2`). Editar
a cor 2/3/4 é placebo — a única coisa que muda é o `<Color Index>` do `.qxw`.

Evidência:

- `packages/engine/src/rgbmatrix.rs:416-446` — `calculate_color_delta` só olha
  `colors[1]`; `color_for_step` = `start + delta*idx/(n-1)`.
- `.scratch/construcao/notes/f13b-semantica-rgbmatrix.md` §2.1–2.2 — 5 slots
  existem no fork, mas a interpolação é start→end e `acceptColors()=2` para script.
- `ui/src/setup/functions/MatrixGallery.tsx:445-488` e
  `ui/src/console/modals/MatrixEditor.tsx:168-208` — renderizam os 5.
- Harness: `colors_2_to_4_have_no_effect_on_the_output` — com 0=branco, 1=vermelho
  e 2=verde, 200 ticks de saída RGB mantêm **R ≥ G** (o verde da cor 2 nunca
  aparece); a cor 2 é devolvida no estado (`color_argb(2) = 0xFF00FF00`) sem uso.

Reprodução:

1. Selecione uma matriz existente e ponha a cor 0 branca e a cor 1 vermelha.
2. Ponha a cor 2 verde e a cor 3 azul.
3. Rode/observe: a matriz só alterna branco↔vermelho; verde/azul não aparecem.

Anexo: **remover a cor 0 não a deixa "inválida"** (tooltip em
`MatrixGallery.tsx:477` e `MatrixEditor.tsx:198`): o motor repõe `DEFAULT_START`
vermelho (`rgbmatrix.rs:280-292`), então o × da cor 0 na prática troca para
vermelho. Só 1–4 ficam `None` (e mesmo assim 2–4 não são usados).

## Parecer

**Veredito de Palco:** Aprovado com Ressalvas de Ergonomia.

**O que funciona bem:** cor 0 (inicial) e cor 1 (final) mudam o look e o preview
da cor 0 reage na hora.

**Atritos de Operação:**
- **[SUGESTAO MA3 MODERNIZADA]** Cinco swatches sem indicação de quais valem é
  ruído em pre-produção; o operador perde tempo escolhendo uma cor que o script
  não usa.
- **[ERGONOMIA / LENTIDAO]** O `.qxw` guarda lixo que o fork também ignora, mas
  ninguém no palco sabe disso.

**Cenário de Teste Prático:**
1. Monte uma matriz em RGB.
2. Tente pintar uma faixa de verde pela "cor 2" — nada acontece; o operador parte
   para o script como se a tela estivesse quebrada.

## Proposta (menor conserto)

**Engine:** expor no `rgbmatrix.state` se o script aceita 1 ou 2 cores (ou um
`accepts_colors: 2|3` — o `LuaScript` já sabe o apiVersion).

**UI:** com `accepts_colors <= 2`, mostrar só as cores **0 e 1** (ou desabilitar
2–4 com tooltip "não usada por este script"). Um diff de ~10 linhas no `.map` das
cores.

## Aceite

- [ ] Com um script apiVersion 2, a UI mostra 0 e 1 (ou 2–4 desabilitadas com
      motivo); o estado devolve o mesmo conjunto.
- [ ] Um script apiVersion 3 (se aparecer) continua podendo usar as 5.
- [ ] Nenhuma cor deixa de ser persistida (`<Color Index>` preservado no save).

## Answer

Galeria e modal renderizam só as cores **0 e 1**, com a nota "só início e fim
entram na animação; 2–4 não são usadas pelos scripts atuais". A cor 0 removida
mostra o vermelho padrão na amostra (sem opacidade) e o tooltip diz "usa o
vermelho padrão"; a cor 1 removida fica apagada e avisa "sem cor final". O estado
e a persistência seguem intocados (o engine continua guardando todos os
`<Color Index>`).

Teste em `matrizes-galeria.test.tsx`: estado com 5 cores → só `Cor 0`/`Cor 1` no
DOM, `Cor 2` ausente, valor da cor 0 nula em `#ff0000` e tooltip com "vermelho
padrão". Um script apiVersion 3 continua usando as 5 no engine (a UI não oferece
os slots 2–4 porque nenhum script atual os usa).
