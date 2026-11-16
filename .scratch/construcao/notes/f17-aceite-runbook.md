# F1.7 — Runbook do aceite (culto real com o fork de banco)

> Para o Eric executar no dia. O registro do resultado vai no fim deste arquivo
> (ou num novo `notes/f17-resultado.md`).

## Antes do culto

1. **App**: `./target/debug/openlights-app --project "~/Documents/SeuShow.qxw" --fixtures <dir> --scripts ~/Library/Application\ Support/QLC+/RGBScripts --operate`
   (o `--fixtures` pode ser a pasta de Fixtures do QLC+; o `--scripts` deve ser a
   mesma que o fork usa em produção).
2. Verifique no app: `cliente conectado (control)`; a VC renderiza o layout
   real; o projeto é o certo (nome no cabeçalho).
3. **Rede**: o app transmite Art-Net do patch do `.qxw` (outputIP do arquivo ou o
   `Name` quando é IP). Confirme que os universos patcheados aparecem
   (`outputs Art-Net: [...]`) e que os controladores respondem.
4. **Banco**: o fork fica rodando com o mesmo show (e o mesmo patch) para trocar
   em qualquer problema — é o "fork de banco" combinado.

## Durante

- Opere pelo app (botões, dial, sliders, Simple Desk).
- Se algo divergir do esperado: **troque para o fork** e anote o horário + o que
  foi feito (o `commands.jsonl` não é gerado pelo app na v1; considere rodar o
  `serve` com `--commands` numa próxima rodada para replay).

## Depois

- Registrar: data, local, rig, universos/art-net em uso, o que funcionou, o que
  falhou, tempo total no app vs fork, e qualquer situação em que o fork foi
  necessário.
- Se houver divergência de DMX: salvar o `.qxw` da sessão e abrir ticket com o
  roteiro; o harness (`notes/gate-f1` + `notes/gate-f13`) tenta reproduzir.

## Registro

_(pendente — preencher após o culto)_
