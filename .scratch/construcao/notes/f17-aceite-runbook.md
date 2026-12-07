# F1.7 — Runbook do aceite (culto real com o fork de banco)

> Para o Eric executar no dia. O registro do resultado vai no fim deste arquivo
> (ou num novo `notes/f17-resultado.md`).

## Antes do culto

1. **App**: `npx --prefix ui tauri dev` para operar com hot reload (último projeto
   lembrado ou o demo) ou `npx --prefix ui tauri build` para o bundle. Ctrl+C
   para parar. Só o binário release (sem bundle):
   `npm --prefix ui run build` e
   `cargo build --release -p openlights-app --features custom-protocol`, depois
   `target/release/openlights-app --operate`.
   As pastas de fixtures/scripts vêm da biblioteca do QLC+ por padrão.
2. Verifique no app: `cliente conectado (control)`; a VC renderiza o layout
   real; o projeto é o certo (nome no cabeçalho).
3. **Rede**: o app loga o plano no stderr — `Art-Net: interface en0 10.0.0.2 ·
   broadcast 10.0.0.255 · universos [0]` e uma linha por universo (uni Art-Net,
   modo, destino). Confira:
   - a interface é a do rig (`--artnet-interface 10.0.0.2` fixa; sem o flag vale
     a `Line` do `.qxw`, que é um índice e muda de máquina);
   - sem `outputIP` no `.qxw` o destino é o **broadcast da interface**
     (`10.0.0.255:6454`) — nunca `255.255.255.255` nem o `Name` do arquivo;
   - avisos (loopback escolhida, `Line` fora da faixa, `outputIP` inválido)
     aparecem como `aviso Art-Net: ...` — corrija antes de subir.
   Diagnóstico rápido da lista de interfaces: `cargo run -p
   openlights-artnet --example interfaces`.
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
