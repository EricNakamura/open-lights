# 01 · Atalhos morrem com o foco do último controle; Espaço é sequestrado pelo botão focado

Type: task
Status: resolved
Severity: critico
Effort: S

## Relato

O handler global de verbos trata **qualquer** `INPUT` como “está digitando” e
sai cedo. Os faders do console e o Grand Master são `<input type="range">`
invisíveis; depois de arrastar um fader o range continua focado, e
`S`/`C`/`1–9`/`L`/`U`/`B`/Espaço param de responder até o operador clicar em
outro lugar.

`ui/src/console/useConsoleHotkeys.ts:19-25`
```ts
function isTypingTarget(target: EventTarget | null): boolean {
  const element = target as HTMLElement | null;
  if (!element) return false;
  const tag = element.tagName;
  if (tag === "INPUT" || tag === "TEXTAREA" || tag === "SELECT") return true;
  return element.isContentEditable;
}
```
`ui/src/console/useConsoleHotkeys.ts:73-75`
```ts
const onKeyDown = (event: KeyboardEvent) => {
  if (event.metaKey || event.ctrlKey || event.altKey) return;
  if (isTypingTarget(event.target)) return;
```
O fader da bancada (`ui/src/console/bank/Bank.tsx:437-452`) e o MASTER
(`ui/src/console/TopBar.tsx:224-232`) são exatamente esse input. Ninguém devolve
o foco depois do gesto (`Shell.tsx` não tem `blur`/`pointerup` global; só o
modo Atalhos faz `blur`). Como o bloco de F1–F8 vem **depois** do
`isTypingTarget` (`useConsoleHotkeys.ts:76-89`), o flash por tecla também morre
depois de mexer num fader/encoder.

Segundo efeito, no mesmo handler: com um `<button>` focado, Espaço é ignorado
**sem `preventDefault`**, então o navegador ativa o botão. Depois de clicar
numa cena, Espaço (que deveria ser Tap Tempo) **desliga a cena que está
rodando**; num fader, dá flash; no grupo, seleciona; no STORE, arma/desarma.

`ui/src/console/useConsoleHotkeys.ts:178-193`
```ts
case " ": {
  // Prioridade: cue list focada → GO; botão focado → deixa o botão
  // ativar (acessibilidade); senão Tap Tempo.
  const active = document.activeElement as HTMLElement | null;
  ...
  if (active && (active.tagName === "BUTTON" || active.tagName === "A")) return;
  handle();
  const result = tapBpm(taps.current, performance.now());
```
Em WebKit, clique de
mouse não foca botão; em WebView2 (Windows, alvo declarado no repo) foca — e
por teclado foca em qualquer plataforma. O range, porém, é focado nos dois.

**Cenário real:** o operador sobe o fader do wash no meio da música e tenta
`S` para armar STORE ou `1` para selecionar a frente. Nada acontece: o foco
está no range invisível. Ele então clica na cena que quer atualizar e toca
Espaço para acertar o BPM; a cue para.

## Parecer

**Veredito de Palco:** Risco de Acidente ao Vivo.

**Atritos de Operação:**
- **[CRITICO - SHOWSTOPPER]** Depois de qualquer ajuste de fader/encoder, os
  verbos de console e o flash F1–F8 ficam mortos sem aviso (o StatusBar não
  muda).
- **[CRITICO - SHOWSTOPPER]** Espaço (Tap Tempo/GO documentado) vira o clique
  do último botão focado; numa cena rodando, apaga a cena.
- **[ERGONOMIA / LENTIDAO]** O operador precisa “clicar no vazio” para
  recuperar o teclado — no escuro, é um passo invisível.

**Cenário de Teste Prático:**
1. Ligue uma cena e arraste o fader de um grupo.
2. Sem clicar em mais nada, pressione `1`, `S` e `Espaço`.
3. Repita clicando antes numa célula de cena rodando e tocando Espaço.

## Proposta

**UI-only.** Duas mudanças pequenas, no mesmo arquivo:

1. `isTypingTarget` passa a bloquear só entrada de texto de verdade
   (`TEXTAREA`, `SELECT`, `isContentEditable` e `INPUT` com `type`
   `text|search|number|password|email|url|tel`); `range`, `checkbox`, `radio` e
   `color` não bloqueiam.
2. Espaço deixa de ser “do botão focado” para controles do console: marque as
   células/faders/dock com um `data-console-control` e trate Espaço antes do
   `return` de botão (o `cueId` continua tendo prioridade). Mantenha a exceção
   só para botões dentro de `[data-modal]`.

Alternativa mínima aceitável: dar `blur()` no `onPointerUp`/`onChange` dos
ranges e no `onClick` das células/faders. O item 1 sozinho já devolve os verbos;
o item 2 resolve o Espaço.

## Aceite

- [ ] Com o foco no range do MASTER ou de um fader, `S`, `C`, `1–9`, `L`, `U`,
  `B`, `F1–F8` e Espaço continuam funcionando.
- [ ] Com uma célula de cena rodando focada (clique e teclado), Espaço executa
  Tap Tempo e **não** para a cena; com uma cue list focada, Espaço continua
  dando GO nela.
- [ ] Digitar em BPM, tempos, nomes e busca continua bloqueando os verbos.
- [ ] Regressão coberta em `show.test.tsx`: foco em range + `s`; foco em célula
  rodando + Espaço (sem `function.set_status`).

## Answer

`isTypingTarget` agora bloqueia só `TEXTAREA`/`SELECT`/editável e `INPUT` de
texto/número; range/checkbox/radio não bloqueiam. Espaço é tratado antes do
botão focado (cue list continua com prioridade e modal mantém a ativação
nativa), e a exceção antiga para qualquer `<button>` saiu. O `Shell` marcou a
raiz do console com `data-console-control`. Regressão em
`ui/src/console/safety.test.tsx`: range focado + `s`/`1`/F1, célula rodando +
Espaço (Tap Tempo, sem `function.set_status`), cue list + Espaço e digitação no
BPM bloqueando.
