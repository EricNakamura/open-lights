# F0.5 (follow-up) — Interface de rede do Art-Net

Type: implement
Status: done
Blocked by: —

## Escopo

Corrigir a conexão Art-Net do venue: a interface de saída (10.0.0.2/24, gateway
10.0.0.1) e o destino do ArtDmx. Ref.: `research/05-artnet.md` §4 · fork
`plugins/artnet/src/artnetplugin.cpp`.

## Notes

- **Bug encontrado**: `configure_artnet` usava o `Name` do `<Output>` como
  fallback de **destino unicast** e mandava broadcast para `255.255.255.255` sem
  selecionar interface. Num venue cujo `.qxw` carrega o `Name` antigo
  (`192.168.0.101`), o Art-Net ia para o endereço errado em silêncio (ou saía
  pela rota default, que pode ser o Wi-Fi em vez da Ethernet do rig).
- **Semântica do fork** (agora replicada em `packages/artnet/src/interface.rs`):
  `Line` = índice na lista de IPv4 de todas as interfaces **ordenada
  lexicalmente**; `Name` = rótulo; destino default = **broadcast da interface**
  (`10.0.0.2/24 → 10.0.0.255`); `outputIP` → unicast (com o estilo legado
  "0.2" → `x.y.0.2`); loopback → `127.0.0.1`; `SO_BROADCAST` no socket.
- **CLI/app**: `--artnet-interface <ip>` (`serve`, `run` e app) vence a `Line`;
  log do operador com interface/broadcast/universos/destinos + avisos; probe
  `cargo run -p openlights-artnet --example interfaces`.
- **Testes**: 9 no crate `artnet` (broadcast, ordem lexical, `Line`,
  preferência/aviso, auto-pick, destino/legado/inválido, loopback e broadcast
  dirigido ponta-a-ponta) + 4 no CLI (o `Name` não é destino; unicast/legado;
  override; aviso de loopback). 170 testes no workspace.
- **Verificado ao vivo** (esta máquina, sem 10.0.0.x): corpus
  (`Name="192.168.0.101"`, `Line="2"`) → `interface en0 192.168.1.49 ·
  broadcast 192.168.1.255`, 150 pacotes em 3 s capturados em `0.0.0.0:6454`;
  gates F1/F2 (edição)/F2 (patch)/F3a verdes depois da mudança.
- **Fora do v1**: autoconfig por ArtPoll, `ifacewait` e a UI de escolha da
  interface (o log + o flag resolvem).
