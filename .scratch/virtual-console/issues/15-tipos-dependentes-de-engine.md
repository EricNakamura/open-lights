# Tipos de widget dependentes de engine

Type: grilling
Status: superseded (29/nov/2026 — ver console-redesign, issue 22)
Blocked by: 03

## Status — 29/nov/2026

**Superseded pelo esforço `console-redesign`** (49 issues fechadas): o app adotou o console SHOW/SETUP + programmer e as telas clássicas (Virtual Console, Simple Desk, Monitor, Editores) foram para **quarentena** (issue 22 do `console-redesign` — fora do app, código e testes preservados). A spec da VC em paridade com o fork deixou de ser o destino do produto. O arquivo fica como pesquisa de referência (anatomia, propriedades de XML, contrato de edição); reabrir este ticket só se o VC voltar como tela.

## Question

Resolver o desenho dos tipos que o engine ainda não opera: Cue List, XY Pad, Animation, Clock, Audio Triggers e matrizes (Button/Slider). Para cada um:

- propriedades e estados da UI;
- contrato necessário no protocolo;
- o que já dá para implementar (Animation sobre o RGBMatrix; matrizes como frames de widgets comuns; Clock só UI?);
- qual feature de engine bloqueia o resto (cue stack, EFX, áudio, clock);
- resolver as decisões D7 (multipage destrutivo ao desligar) e D8 (expor página do widget no inspetor), herdadas do ticket 04 §10;
- o tag XML do Animation é `Matrix` no fork (`vcmatrix.h:43`) — confirmar contra o corpus;
- Button/Slider Matrix são **ações de criação**, não tipos: geram Frame (normal ou Solo, no caso dos botões) com N filhos comuns — decidir se a biblioteca reproduz isso.

Gerar tickets por tipo quando a pergunta estiver afiada.