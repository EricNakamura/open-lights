# 02 · Flash e Testar podem ficar presos em 100%

Type: task
Status: resolved
Severity: critico
Effort: S

## Relato

Há três caminhos de “flash/bump” no console e nenhum tem release garantido.

**a) Flash de grupo com teclado se auto-sabota no repeat.** O `flashOn` grava
`previous.current = group.master` a **cada** keydown; com o auto-repeat do
sistema, o segundo keydown grava `255` como “valor anterior”. No keyup,
`flashOff` restaura `255`: o grupo fica em 100%.

`ui/src/console/bank/Bank.tsx:596-603`
```ts
const set = (value: number) =>
  client.send({ cmd: "group.set_master", id: group.id, value });

const flashOn = () => {
  previous.current = group.master;
  set(255);
};
const flashOff = () => set(previous.current);
```
`ui/src/console/bank/Bank.tsx:649-662`
```tsx
<button
  onPointerDown={flashOn}
  onPointerUp={flashOff}
  onPointerCancel={flashOff}
  onPointerLeave={flashOff}
  onKeyDown={(event) => {
    if (event.key === "Enter" || event.key === " ") {
      event.preventDefault();
      flashOn();
    }
  }}
  onKeyUp={(event) => {
    if (event.key === "Enter" || event.key === " ") flashOff();
  }}
```
Não há guarda de `event.repeat`. O primeiro repeat chega ~500 ms depois, já
com o evento `group.master = 255` do primeiro toque re-renderizado, então o
handler grava 255 como “anterior”.

**b) Flash de fader e Testar não sobrevivem à perda de foco.** O F1–F8 manda
`active: true` no keydown e **só** desliga no keyup do mesmo teclado; o botão
FLASH depende de pointerup/cancel; o “Testar” do card depende de pointerup/
leave. Se a janela perde o foco (Alt-Tab, notificação, clique em outro monitor
no meio do gesto), o keyup/pointerup não chega.

`ui/src/console/useConsoleHotkeys.ts:202-211`
```ts
const onKeyUp = (event: KeyboardEvent) => {
  const flash = /^F([1-8])$/.exec(event.key);
  if (!flash) return;
  event.preventDefault();
  client.send({
    cmd: "console.fader_flash",
    slot: Number(flash[1]) - 1,
    active: false,
  });
};
```
Não existe listener de `blur`/`visibilitychange` em `ui/src/console` nem em
`ui/src/setup` (grep). No `PlaybackFader`, a guarda `flashing.current`
(`Bank.tsx:379-384`) piora o quadro: depois de um release perdido ela fica
`true`, então o próximo toque **não** envia `active: true` de novo — o fader
segue em 255 até o próximo release.

`ui/src/console/bank/Bank.tsx:379-384`
```ts
const flashing = useRef(false);
const flash = (active: boolean) => {
  if (flashing.current === active) return;
  flashing.current = active;
  client.send({ cmd: "console.fader_flash", slot: fader.slot, active });
};
```
`ui/src/setup/patch/FixtureCard.tsx:129-153` usa o mesmo padrão pointerdown/up
para `fixture.locate` (que também tem prioridade sobre tudo).

**Cenário real:** no busking, o operador segura F3 para dar um bump no wash,
recebe uma mensagem no sistema e solta o foco antes da tecla; o wash fica em
100% até alguém apertar F3 de novo. Ou segura Espaço/Enter no FLASH do grupo
para dar um bump, e o grupo fica em cheio.

## Parecer

**Veredito de Palco:** Risco de Acidente ao Vivo.

**Atritos de Operação:**
- **[CRITICO - SHOWSTOPPER]** Saída pode ficar travada em 100% sem o operador
  ter mandado (grupo, fader ou locate de teste).
- **[ERGONOMIA / LENTIDAO]** Recuperar exige descobrir qual controle ficou
  preso; no escuro, o fader/grupo está apenas “cheio”, sem marca de FLASH.

**Cenário de Teste Prático:**
1. Segure Enter num FLASH de grupo por 2 s e solte: confira que o grupo volta
   ao valor anterior.
2. Segure F1, dê Alt-Tab (ou clique fora da janela) e solte: confira que o
   fader volta.
3. Faça o mesmo com o botão FLASH do fader e com o “Testar” de um card do
   SETUP.

## Proposta

**UI-only**, no mesmo padrão dos três controles:

- Ignorar `event.repeat` no keydown do FLASH de grupo (e guardar `previous`
  uma vez só, por gesto).
- Registrar no `Shell` (ou num hook único) um release de emergência: em
  `window.blur`/`visibilitychange` (hidden), enviar `console.fader_flash
  active:false` para todo slot com flash ativo, `group.set_master` para o valor
  guardado e `fixture.locate ... on:false` para os “Testar” ativos — e zerar as
  guardas locais.
- Opcional mais barato: usar `pointercancel`/`lostpointercapture` e um timeout
  de segurança de 10 s por flash.

## Aceite

- [ ] Segurar Espaço/Enter no FLASH do grupo e soltar restaura o valor
  anterior (nunca 255 por repeat).
- [ ] Perder o foco da janela com F1–F8, FLASH de fader ou Testar pressionado
  libera todos os bumps; a saída volta ao valor anterior.
- [ ] O toast de “fader não configurado” não vira loop com tecla presa.
- [ ] Teste de regressão: keydown repetido no grupo + `blur` no meio do gesto.

## Answer

O FLASH de grupo guarda o `previous` uma vez por gesto e ignora `event.repeat`
(pointerdown com captura também); FLASH de fader (`flashing.current`), F1–F8
(`activeFlashes`) e o "Testar" do SETUP liberam no `pointerup`/keyup e, como
rede de segurança, em `window.blur`/`visibilitychange` (hidden), zerando as
guardas locais para o próximo gesto. Regressão em
`ui/src/console/safety.test.tsx`: repeat no FLASH de grupo nunca restaura 255,
blur no meio libera grupo/fader/locate e um novo gesto volta a acender.
