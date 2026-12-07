# 03 · Locate e Simple Desk ficam ativos e invisíveis no SHOW

Type: task
Status: resolved
Severity: critico
Effort: S

## Relato

Dois overrides de teste têm prioridade acima de tudo no engine e **não** são
liberados nem mostrados quando se sai do SETUP para o SHOW.

**Locate** (dimmer a 255 numa camada `Locate`):
- é um toggle no card (`ui/src/setup/patch/FixtureCard.tsx:34-36`) e na tabela
  (`ui/src/setup/tech/TechTable.tsx:247-261`), e
- a tecla `L` no SHOW também liga/desliga para a seleção
  (`ui/src/console/useConsoleHotkeys.ts:136-145`).
- `state.locate` só é consumido pelo SETUP (`SetupScreen.tsx:143,156`); o SHOW
  não mostra badge nenhum. O `StatusBar` não considera `locate`.

`ui/src/setup/patch/FixtureCard.tsx:33-36`
```ts
const cardIds = card.fixtures.map((fixture) => fixture.id);
const located = cardIds.every((id) => locate.includes(id));
const locateOn = () =>
  client.send({ cmd: "fixture.locate", fixtures: cardIds, on: !located });
```
O engine confirma que é camada que vence tudo: “Fader próprio na prioridade
`Locate` (extensão; vence tudo): os dimmers das fixtures testadas vão a 255”
(`packages/engine/src/mastertimer.rs:1244-1245`).

**Simple Desk** (prioridade `SimpleDesk`, valor cru por canal):
- o DESK escreve com `simpledesk.set_channel`
  (`ui/src/setup/desk/DeskView.tsx:52-59`);
- ao sair do modo/montar outro (`useEffect` de assinatura), o cleanup **só
  cancela o stream**; não solta os canais:
  `ui/src/setup/desk/DeskView.tsx:27-30`
  ```ts
  useEffect(() => {
    client.send({ cmd: "subscribe", channels: [universe], channels_hz: 25 });
    return () => client.send({ cmd: "subscribe", channels: [], channels_hz: 25 });
  }, [client, universe]);
  ```
- não existe evento de estado de Simple Desk no protocolo; o SHOW vê só o
  `channels.values` pós-GM, sem saber que aquele canal está forçado.
- contraste: o “Testar no show” do editor de fixtures **solta** os canais no
  unmount e ao trocar de alvo (`ui/src/setup/fixtures/FixturesView.tsx:204-213`).

**Cenário real:** antes do show o operador abre o SETUP, dá Locate em dois
movings para conferir e vai para o SHOW pelo F9. Os dois ficam em 100%,
brancos, no meio da cena, e não há nada na tela do SHOW dizendo “locate ativo”.
Ou sobe um canal no DESK para achar um aparelho e sai; aquele canal fica
congelado no valor de teste, vencendo as cenas.

## Parecer

**Veredito de Palco:** Risco de Acidente ao Vivo.

**Atritos de Operação:**
- **[CRITICO - SHOWSTOPPER]** Override de teste vaza para o show e vence as
  cenas; não há como o operador ver de onde vem.
- **[CRITICO - SHOWSTOPPER]** Simple Desk fica em prioridade máxima sem
  indicador nem “soltar tudo” fora do DESK.
- **[ERGONOMIA / LENTIDAO]** Achar o canal forçado exige voltar ao DESK/SETUP e
  procurar; no Locate, exige lembrar qual aparelho foi tocado.

**Cenário de Teste Prático:**
1. No SETUP, dê Locate em 2 aparelhos; volte ao SHOW e dispare uma cena.
2. Confira a saída: os 2 continuam em 100% e a tela do SHOW não avisa.
3. No DESK, suba um canal e saia para o SHOW; confira que ele segue forçado.

## Proposta

**UI-only na maior parte; protocolo só se quiser indicador de Simple Desk no
SHOW.**

1. `SetupScreen`/`TechView`/`PatchArea`: no unmount (sair do SETUP), enviar
   `fixture.locate { fixtures: state.locate, on: false }`.
2. `DeskView`: no unmount (troca de modo/aba), enviar
   `simpledesk.reset { universe }` para o universo que a tela editou — mesmo
   contrato que o “Testar no show” do editor de fixtures já usa.
3. `ShowScreen`/`StatusBar`: badge `LOCATE ATIVO · N` (dado já existe em
   `state.locate`) e, se o passo 2 for rejeitado por algum motivo, um botão
   “soltar overrides”.
4. Opcional: evento `simpledesk.state { channels[] }` (protocolo + engine) para
   o badge de Simple Desk residual; sem ele, o passo 2 já elimina o vazamento.

## Aceite

- [ ] Locate ligado no SETUP desaparece ao voltar ao SHOW (e a saída volta ao
  que as cenas mandam).
- [ ] Canal mexido no DESK volta ao controle normal ao sair do DESK.
- [ ] `L` no SHOW acende/apaga Locate e o SHOW exibe um badge enquanto houver
  algum locado.
- [ ] Cobertura: unmount de `SetupScreen`/`DeskView` emite os resets; teste de
  regressão do `L` + badge.

## Answer

`SetupScreen` solta o Locate no unmount (`fixture.locate {fixtures, on:false}`)
e o `DeskView` manda `simpledesk.reset {universe}` ao desmontar/trocar de
universo. O SHOW ganhou a barra `LOCATE ATIVO · N` (com **Soltar locate**)
enquanto `state.locate` não vazia; a tecla `L` continua alternando. Testes:
unmount do SETUP e do DESK, `L` + badge e o botão de soltar. Limitação: sem
evento `simpledesk.state`, o SHOW não mostra um indicador de canal residual do
Simple Desk — o reset no unmount elimina o vazamento, mas o badge não existe.
