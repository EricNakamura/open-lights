# SAÍDAS: protocolo/status por universo (USB-DMX, Enttec, Hz reais)

Type: implement
Status: needs-triage
Blocked by: —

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

Refs: `crates/artnet`, `crates/cli/src/lib.rs`, quadro 06 da referência.
