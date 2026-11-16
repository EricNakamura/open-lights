# Open Lights

Versão web do [fork LEGACY do QLC+](https://github.com/EricNakamura/qlcplus-LEGACY): controle de iluminação ao vivo em Rust + UI web, rodando local, na rede dos equipamentos (Art-Net).

**Status**: em construção — F0–F2 fechadas (engine, Art-Net, `.qxw`, VC, UI, app, editores), F3 em andamento. Spec em [`SPEC.md`](SPEC.md), plano em [`docs/plano-de-construcao.md`](docs/plano-de-construcao.md). O mapa do esforço vive em `.scratch/web-version/`, os gates/tickets em `.scratch/construcao/`, as decisões em `docs/adr/` e o vocabulário em `GLOSSARY.md`.

## Rodar

```bash
./openlights                       # build (UI + release) e roda; lembra o último projeto
./openlights ~/Documents/Show.qxw  # define o projeto
./openlights --artnet-interface 10.0.0.2 --operate
./openlights stop                  # para · ./openlights status · ./openlights help
```

O app roda o engine a 50 Hz + a UI no mesmo processo e transmite Art-Net do patch
do `.qxw` (destino = broadcast da interface ou o `outputIP` do arquivo; o log
mostra o plano). Os **gates de conformidade** com o fork (harness) ficam em
`.scratch/construcao/notes/gate-*/` — `./run-gate.sh` cada um.

Licença: Apache 2.0 — ver `LICENSE`.
