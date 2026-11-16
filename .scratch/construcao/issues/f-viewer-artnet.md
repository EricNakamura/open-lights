# Visualizador Art-Net (ferramenta separada)

Type: implement
Status: done
Blocked by: —

## Escopo

Um visualizador Art-Net **independente do app** (nada de WebSocket/engine): só
escuta os datagramas da rede em `:6454`, como uma interface faria. Serve para
conferir no fio o que o app (ou o fork) está transmitindo.

## Notes

- **Crate próprio**: `tools/artnet-viewer` (pacote `openlights-viewer`, binário
  `artnet-viewer`), separado da app; reusa só o *codec* (`openlights-artnet`).
- **Codec**: `parse_artdmx` (+ `opcode`) e `encode_artpollreply` no
  `crates/artnet/src/codec.rs` — 3 testes novos (round-trip do ArtDmx, tolerância
  de `Length`/datagrama curto, PollReply ↔ parser; ShortName de 18 bytes com o
  18º nulo).
- **Visualizador** (`src/view.rs` puro + `src/main.rs` do socket, 6 testes):
  header (pacotes, taxa, DMX/poll/reply/outros, fontes), um painel por universo
  (32×16 células coloridas por ANSI, sequência, idade, pacotes) e a linha de
  **canais ativos com valores**; `--dump` (uma linha por pacote + totais),
  `--universe`, `--values a-b`, `--hz`, `--seconds`, `--reply`
  (ArtPollReply → o app/QLC+ te "descobrem" como nó; desligado por padrão para
  não disparar o autoconfig do fork num show).
- **SO_REUSEADDR/REUSEPORT** antes do bind: convive com o app e com o QLC+ na
  mesma máquina (todos em `:6454`).
- **Smokes reais** (`notes/f-artnet-viewer/`): sender sintético (5 ArtDmx +
  ArtPoll) → dump com as 5 linhas e os totais ✓; `--reply` → o sender recebe
  `0x2100` com nome `"Open Lights"` ✓; TUI em pty (`script`) com ANSI e
  `ativos (2): 0=50 2=255` ✓; **`serve` do app ao vivo** → 223 ArtDmx em 4,5 s
  (~50 Hz) + 2 ArtPoll vindos de `192.168.1.49` ✓; com o cenário do gate F3 →
  `ch[0..7]=2,0,…` → `=200,0,255,…` (o fade real no fio) ✓.
- **Fora do v1**: RDM, ArtSync, filtro por fonte, gravar captura (o harness tem
  o `capture.py` para isso).
