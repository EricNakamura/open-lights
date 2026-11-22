# Tipos de widget dependentes de engine

Type: grilling
Status: open
Blocked by: 03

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