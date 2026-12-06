# 06 · Stage PiP, DMX OUT e reconexão disputam a única assinatura de canais

Type: task
Status: resolved
Severity: ergonomia
Effort: S

## Relato

O protocolo tem **uma assinatura por conexão**, e a última vence:

`packages/protocol/README.md:21-24`
```md
- **Stream do Monitor** ... `{"cmd":"subscribe","channels":[0],"channels_hz":25}`
  → o host passa a emitir `channels.values` nessa taxa ...
  Uma assinatura por conexão (a última vence) e é limpa ao desconectar.
  `channels: []` cancela a assinatura da conexão (unsubscribe: nada é emitido).
```
Há **três** donos independentes no SHOW:

1. **Stage PiP** assina todos os universos a 15 Hz enquanto aberto
   (`ui/src/console/ShowScreen.tsx:192-198`):
   ```ts
   const channels = Array.from({ length: Math.max(1, state.universes) }, (_, index) => index);
   client.send({ cmd: "subscribe", channels, channels_hz: STAGE_HZ });
   ```
2. **Drawer do programmer (EDIT)** assina só o universo 0 a 12 Hz e, no
   cleanup, manda `channels: []`
   (`ui/src/console/drawer/ProgrammerDrawer.tsx:36-41`):
   ```ts
   client.send({ cmd: "subscribe", channels: [0], channels_hz: 12 });
   return () => client.send({ cmd: "subscribe", channels: [], channels_hz: 12 });
   ```
3. O `EngineClient` reconecta sozinho (`ui/src/protocol.ts:612-617`), mas o
   `welcome` só reconsulta listas (`App.tsx:33-46`); ninguém reassina.

Consequências concretas:
- **EDIT com o PiP aberto:** o drawer assina `[0]` a 12 Hz depois do palco
  (irmão posterior na árvore); como a última vence, o palco perde os universos
  1+ — fixtures aparecem apagadas (`universeValues` sem os canais) mesmo
  estando acesas.
- **EDIT → LIVE com o PiP aberto:** o cleanup do drawer manda `channels: []` e
  o StagePanel não re-assina (deps `[stageOpen, universes, client]` não mudam);
  o palco congela no último frame.
- **Reconnect** (engine reiniciou, Wi-Fi do nó, etc.): a assinatura é limpa na
  queda, e nenhum efeito depende de `state.status`, então palco e DMX OUT ficam
  parados no último valor depois de “reconectando”.

O `subscribe` do drawer é aceito (e testado) como “sair do EDIT cancela a
assinatura” (`show.test.tsx:636-639`) — sem saber que o mesmo cancelamento
mata o palco.

**Cenário real:** palco de 2 universos, operador em EDIT com o PiP aberto
ajustando cor; metade do rig aparece preta no palco 2D. Ele sai para LIVE pelo
toggle com o palco aberto e o desenho congela; se o engine reconectar, o
palco/DMX OUT continuam mentindo.

## Parecer

**Veredito de Palco:** Aprovado com Ressalvas de Ergonomia.

**Atritos de Operação:**
- **[ERGONOMIA / LENTIDAO]** O palco 2D — instrumento de conferência — omite
  universos ou congela, sem sinal de “stale”.
- **[ERGONOMIA / LENTIDAO]** Depois de reconectar, a tela parece viva mas não
  atualiza; o operador pode tomar decisão em cima de cor antiga.
- **Sugestão MA3 modernizada:** um único “monitor owner” por conexão, com a
  maior taxa pedida e a união dos universos; os componentes só leem o store.

**Cenário de Teste Prático:**
1. Show com 2 universos, PiP aberto, entre em EDIT.
2. Confira as fixtures do universo 2 no palco (devem estar acesas).
3. Saia para LIVE com o PiP aberto e confira se o palco continua atualizando.
4. Derrube/reinicie o engine e confira se palco e DMX OUT voltam a andar.

## Proposta

**UI-only.** Centralizar a assinatura em **um** efeito no `ShowScreen`:

- calcular `channels` = união de “universos do show” quando o PiP está aberto,
  e `[0]` quando só o drawer está aberto (ou o PiP aberto já cobre o drawer);
- `channels_hz` = `Math.max(15, 12)`;
- incluir `state.status` na lista de dependências e reenviar o `subscribe`
  quando `welcome`/status virar `open` (reconexão);
- o drawer deixa de assinar: só lê `state.channels`/`state.universeValues`.

Se preferir manter o drawer como dono no EDIT, então ele deve assinar os
universos que o palco precisa, com a taxa do palco, e não cancelar quando o
palco estiver aberto.

## Aceite

- [ ] Em EDIT com o PiP aberto, fixtures de todos os universos aparecem no
  palco com a cor/dimmer reais.
- [ ] Sair de EDIT para LIVE com o PiP aberto mantém o stream vivo.
- [ ] Após reconectar, palco e DMX OUT voltam a atualizar sem reload.
- [ ] Só uma mensagem `subscribe` ativa por conexão (teste de ordem/valor).

## Answer

A assinatura ficou única no `ShowScreen`: união dos universos com o PiP aberto,
`[0]` quando só o drawer do EDIT precisa do DMX OUT, a `max(15,12)` Hz, e
`state.status` nas dependências para reassinar após o reconnect. O
`ProgrammerDrawer` não assina mais — só lê `state.channels`. Testes: EDIT com
PiP aberto mantém `[0,1]` a 15 Hz (sem `[0]` a 12), sair do EDIT não cancela e
reconectar reenvia a assinatura.
