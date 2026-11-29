# Linguagem visual dos widgets e chrome

Type: prototype
Status: superseded (29/nov/2026 — ver console-redesign, issue 22)
Blocked by: 02, 03

## Status — 29/nov/2026

**Superseded pelo esforço `console-redesign`** (49 issues fechadas): o app adotou o console SHOW/SETUP + programmer e as telas clássicas (Virtual Console, Simple Desk, Monitor, Editores) foram para **quarentena** (issue 22 do `console-redesign` — fora do app, código e testes preservados). A spec da VC em paridade com o fork deixou de ser o destino do produto. O arquivo fica como pesquisa de referência (anatomia, propriedades de XML, contrato de edição); reabrir este ticket só se o VC voltar como tela.

## Question

Protótipo visual dos widgets operáveis e do chrome:

- Button (off/monitor/active/flash/disabled), Slider/Knob, SpeedDial, Frame/SoloFrame, Label, Cue List, XY Pad, matrizes, Clock e GM;
- tokens de cor, tipografia, hairlines, ícones e densidade adaptados ao tema dark do Open Lights;
- alvos de toque opcionais e legibilidade à distância/à noite;
- sem pixel parity: validar estados e leitura, não reproduzir o Qt;
- usar a matriz de estados de runtime da pesquisa do ticket 03 (LED/borda do botão, label/feedback do slider, progresso do cue list, crosshair/range do XY, cores da matriz, barras do spectrum etc.).

Fechar tokens e estados a partir do protótipo.