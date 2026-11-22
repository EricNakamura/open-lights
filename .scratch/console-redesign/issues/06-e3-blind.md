# E3 · Blind (saída congelada)

Type: implement
Status: done
Blocked by: —

## Escopo

O modo BLIND do console: com o blind ligado, **nada vai para a saída DMX** (o nó segura o último frame — "SAÍDA CONGELADA"); o engine continua rodando normalmente.

## Notes

- **Engine/host**: o host (`crates/cli/src/lib.rs`) é quem emite ArtDmx por tick. Adicionar a flag de blind ao estado do host e **parar de chamar a emissão** enquanto ligada (não enviar zeros — decisão 5 do mapa: o nó mantém o último frame). Preservar ArtPoll/ArtPollReply? Decisão: durante o blind o processo não transmite ArtDmx; ArtPoll continua (é descoberta, não saída). Confirmar no teste.
- **Protocolo** (`schema.rs` + `dispatch.rs`): `engine.blind { on: bool }`; flag em `engine.state` e no evento `state` (`blind: bool`), junto de `blackout/grandmaster`.
- **UI**: chrome vermelho + mensagens entram na 07 (esta fatia só garante engine/estado).
- **Nota**: blind v1 congela **tudo** (não é "edição invisível por-programmer" — issue 20); blackout continua sendo o corte explícito (envia zeros), são coisas diferentes.
- Estado do blind não vai para o `.qxw` (sessão).

## Critérios

- Com blind ligado não sai nenhum datagrama ArtDmx no fio (teste no estilo dos gates existentes, com socket local); ao desligar, a transmissão retoma o valor corrente sem salto.
- `engine.state`/`state` carregam a flag; teste de protocolo.

## Entrega (22/nov/2026)

- **Engine**: `MasterTimer::blind` + `set_blind`; `engine.blind { on }` no protocolo e `blind` em `engine.state` e `state`.
- **Host** (`crates/cli`): a emissão virou `transmit(&timer, &patched, &changed, &mut controller)`; com blind ligado **nenhum ArtDmx** é enviado (o nó segura o último frame — "SAÍDA CONGELADA"); o engine segue rodando e os universos calculando. Sem blind volta a transmitir.
- **UI**: tipos do `blind` no `protocol.ts`/`store.ts` (o chrome vermelho e o dock ficam na issue 07).
- **Teste**: `blind_freezes_artdmx` no host (sink gravador: nada no fio com blind, ArtDmx de volta ao desligar). Rust 187 verdes.
- Sem teste de ArtPoll durante o blind (o `serve` não abre socket de poll; a descoberta é do controller — anotado na issue 18).
