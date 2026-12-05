# 04 · Grand Master salta para o ponto do clique no trilho

Type: task
Status: resolved
Severity: critico
Effort: S

## Relato

O MASTER do TopBar é um `<input type="range">` invisível cobrindo os 140 px do
trilho. Um clique (ou um toque acidental de dedo/pulso) no trilho move o thumb
para a posição do clique e dispara `grandmaster.set` com aquele valor — sem
captura relativa, sem “pegar o thumb”, sem confirmação.

`ui/src/console/TopBar.tsx:212-233`
```tsx
const percent = Math.round((value / 255) * 100);
return (
  ...
  <input
    type="range"
    min={0}
    max={255}
    value={value}
    aria-label="Master"
    onChange={(event) => onChange(Number(event.target.value))}
    className="absolute inset-0 w-full cursor-pointer opacity-0"
  />
```
Como o input é o próprio trilho, o clique não é “subir um pouco”: é um salto
para 0–100%. Em Chrome/WebView2 e WebKit, clicar num range move o thumb para a
posição do clique. O MASTER fica na mesma linha do BPM, do PANIC e do BLACKOUT
(`TopBar.tsx:104-165`), então um encostão na área de operação pode mudar a
saída do rig inteiro de uma vez.

Para comparação, os faders de playback e de grupo têm o mesmo problema
(`Bank.tsx:437-452`, `638-647`), mas o efeito é local; o GM é global.

**Cenário real:** no fim de um bloco, o operador dá um toque na tela para
acertar o BPM e o dedo encosta na barra do MASTER. O palco inteiro cai para o
valor do toque (ou sobe a 100%) por um instante — um flash/drop involuntário,
exatamente no escuro.

## Parecer

**Veredito de Palco:** Risco de Acidente ao Vivo.

**Atritos de Operação:**
- **[CRITICO - SHOWSTOPPER]** GM sem captura relativa: um toque no trilho salta
  a saída global, sem confirmação.
- **[ERGONOMIA / LENTIDAO]** O valor percentual não ajuda se o palco já
  mudou; o operador precisa “voltar” ao valor anterior, que não é mostrado.
- **Sugestão MA3 modernizada:** manter o trilho como leitura e só arrastar o
  thumb (ou exigir “pegar” o thumb antes de mover), como uma mesa física — o
  toque no trilho não move o master.

**Cenário de Teste Prático:**
1. Com uma cena rodando, clique no meio e depois no fim do trilho do MASTER
   (sem arrastar o thumb).
2. Confira a saída: ela salta para ~50% e ~100%; o BLACKOUT/PANIC no mesmo
   bloco não é acionado, mas o palco muda.

## Proposta

**UI-only.** Trocar o pad de clique por captura relativa:

- manter um `<input type="range">` só para teclado/acessibilidade, mas com o
  `onChange` só aplicando durante `pointerdown` no **thumb** (ou iniciar um
  modo de arraste que ignora o primeiro salto); ou
- usar um slider de thumb próprio (como o `StagePanel` já faz com
  `setPointerCapture`): `pointerdown` no thumb captura e move relativo; clique
  no trilho apenas foca, não altera.
- Aplicar o mesmo padrão (ou pelo menos impedir o salto) nos faders de grupo e
  de playback.

## Aceite

- [ ] Clicar no trilho do MASTER sem arrastar o thumb não altera o GM.
- [ ] Arrastar o thumb continua movendo 0–255 de forma contínua, sem saltos.
- [ ] Teclado (setas/Home/End) no MASTER continua acessível.
- [ ] Regressão: pointerdown no trilho vs. no thumb no `show.test.tsx`.

## Answer

Novo `ui/src/console/SliderInput.tsx`: o `<input type="range">` fica só para
teclado/acessibilidade; o ponteiro só move ao pegar o thumb (captura relativa
via `setPointerCapture`) e clique no trilho apenas foca. Usado no MASTER
(`TopBar.tsx`), nos faders de grupo e de playback (`bank/Bank.tsx`). Regressão
em `ui/src/console/safety.test.tsx`: pointerdown no trilho do MASTER/fader não
emite, arraste do thumb e `onChange` de teclado emitem.
