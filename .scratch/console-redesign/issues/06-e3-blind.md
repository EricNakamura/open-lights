# E3 · Blind (saída congelada)

Type: implement
Status: ready-for-agent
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
