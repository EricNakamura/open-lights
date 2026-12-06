# F0.5 — Art-Net

Type: implement
Status: done
Blocked by: 04

## Escopo

Módulo nativo: ArtDmx + ArtPoll/ArtPollReply; modos `Standard`/`Full`/`Partial`; autoconfig por universo com aviso; resolução `Name`→`Line`. Ref.: `research/05-artnet.md`.

## Notes

- `packages/artnet`:
  - `codec.rs` — ArtDmx byte a byte (header, `ProtVer 14`, `Length` big-endian **par** com padding, vazio → 2 zeros), ArtPoll (TalkToMe 0x02), parse tolerante do PollReply (universo anunciado `(Net<<8)|(Sub<<4)|SwOut`, shortName com `\0`→espaço, `is_easy_artnet` por OEM **ou** nome).
  - `controller.rs` — os três modos no fio; a quirk da sequência (universo Art-Net ≥4 começa em 0); refresh a cada 100 frames; poll imediato + a cada 150; dedup de nós por IP; **autoconfig casando pelo universo anunciado** (decisão do Eric) com fallback ao comportamento do fork + motivo de skip; `resolve_line` (Nome/IP → índice lexical, com flag de fallback pro aviso).
  - `UdpSink` injetável (testes gravam datagramas; produção = `UdpSocket`).
- Fora do v1 (registrado): resposta a ArtPoll (chega com a UI de nós) e enumeração real de interfaces (`if-addrs` entra no patch de saída da F1).
- **18 testes verdes** no crate (86 no total).
