# SAÍDAS: protocolo/status por universo (USB-DMX, Enttec, Hz reais)

Type: implement
Status: done (26/nov/2026)
Blocked by: —

## Relatório — 26/nov/2026

- **Mudou**: status **real** por universo — o `LineController` conta ArtDmx enviados por saída (`output_frames`); o host mede Hz em janelas de 1 s e emite `output.state { outputs[{universe, transmitting, hz}] }` a ~1 Hz. O modal SAÍDAS mostra `● Transmitindo NHz` / `○ Offline` com esse dado (antes era heurística de conexão) e o header do SETUP ganhou o chip `○ SEM SAÍDA` / `● SAÍDA ATIVA`.
- **Decisões (assumidas)**: o rig é **só Art-Net** — USB-DMX/Enttec ficam como opções **desabilitadas honestas** no protocolo do universo (sem hardware para validar); `transmitting` segura por 3 s para o refresh do modo `Standard` (2 s) não piscar; Hz reportados são medidos, não nominais (design pedia 40 Hz; o tick é 50 Hz e o QA mede ~49,8 no modo Full).
- **Arquivos**: `packages/artnet/src/controller.rs` (contador por saída), `packages/protocol/src/schema.rs` (`OutputStatusInfo` + evento), `packages/protocol/README.md`, `apps/cli/src/lib.rs` (janela de status no loop), `ui/src/setup/{SetupHeader.tsx,modals/OutputsModal.tsx}`, `ui/src/{protocol.ts,store.ts}` (+ testes).
- **Verificação**: `cargo test --workspace` verde (artnet 32, cli 13, engine 132, protocol 24); `npm --prefix ui test` → 68; `tsc -b` limpo; **QA WS real**: serve + sonda → `QA18 OK universe=0 hz=49.8 transmitting`.
- **Gotchas**: com o blind (freeze) os frames param e o status cai para offline sozinho (honesto); `patch.list` segue sendo a configuração e `output.state` o estado vivo.
- **Próximo**: issues 23 (INV/SWAP/CURVA) e 21 (paletas).

## Contexto

O modal `SAÍDAS DMX / REDE` da referência mostra `PROTOCOLO` (Auto USB-DMX, Enttec Open DMX, Art-Net), `DESTINO / INTERFACE` e `STATUS` (`● Transmitindo 40Hz` / `○ Offline`). Hoje só existe patch de saída Art-Net (`patch.set_output`) e nenhum status por universo; o header do SETUP mostra `SEM SAÍDA` (`issues/09`).

## Escopo

- Campo de protocolo por universo no modelo + `.qxw` (como o fork grava o plugin/saída por universo no `InputOutputMap`).
- Suporte real a saída serial/USB-DMX (Enttec Open DMX / Auto) — **só se o rig do Eric tiver**; senão fica lista desabilitada honesta.
- Status real por universo: transmitindo + taxa (Hz) por contador no módulo de saída; offline quando sem interface.
- `SEM SAÍDA` no header quando todos os universos patchados estão offline.

## Em aberto

- Hardware do local: existe Enttec/USB-DMX no rig ou é só Art-Net? (define o escopo real).
- 40 Hz do design: reportar a taxa real, não a nominal (o tick é 50 Hz).

Refs: `packages/artnet`, `apps/cli/src/lib.rs`, quadro 06 da referência.
