# Open Lights

Versão web do [fork LEGACY do QLC+](https://github.com/EricNakamura/qlcplus-LEGACY): controle de iluminação ao vivo em Rust + UI web, rodando local, na rede dos equipamentos (Art-Net).

**Status**: em construção — F0–F2 fechadas (engine, Art-Net, `.qxw`, VC, UI, app, editores), F3 em andamento. A UI segue o **redesenho do console** (SHOW/SETUP + programmer) em [`.scratch/console-redesign/map.md`](.scratch/console-redesign/map.md); a VC-canvas fica como tela clássica até a issue 22. O contrato UI↔engine (todos os comandos/eventos) está em [`packages/protocol/README.md`](packages/protocol/README.md). Spec em [`SPEC.md`](SPEC.md), plano em [`docs/plano-de-construcao.md`](docs/plano-de-construcao.md). O mapa do esforço vive em `.scratch/web-version/`, os gates/tickets em `.scratch/construcao/`, as decisões em `docs/adr/` e o vocabulário em `GLOSSARY.md`.

## Rodar

```bash
npm --prefix ui install                 # primeira vez
npx --prefix ui tauri dev               # dev com hot reload (último projeto lembrado ou o demo)
npx --prefix ui tauri build             # UI + release + bundle (.app/.dmg)

# só o binário release (sem bundle):
npm --prefix ui run build
cargo build --release -p openlights-app --features custom-protocol
target/release/openlights-app --operate
```

O app roda o engine a 50 Hz + a UI no mesmo processo e transmite Art-Net do patch
do `.qxw` (destino = broadcast da interface ou o `outputIP` do arquivo; o log
mostra o plano). Os **gates de conformidade** com o fork (harness) ficam em
`.scratch/construcao/notes/gate-*/` — `./run-gate.sh` cada um.

### Dev com hot reload

Rode da **raiz do repo** (não de `ui/`): o CLI do Tauri acha o
`apps/desktop/tauri.conf.json` nos subdiretórios e o `beforeDevCommand` sobe o
Vite em `:5174`.

```bash
npx --prefix ui tauri dev            # último projeto lembrado (ou o demo)
npx --prefix ui tauri dev -- -- --project ~/Documents/Show.qxw
```

UI e Rust recompilam ao salvar. O Vite usa `strictPort`: se `:5174` estiver
ocupada, o dev falha em vez de abrir a página de outro projeto.

## Visualizador Art-Net (ferramenta separada)

Escuta o fio em `:6454` como uma interface faria — **não fala com o app** (nada de
WebSocket/engine): só lê os datagramas que chegam na rede.

```bash
cargo run --release -p openlights-viewer            # tela viva (universos, canais ativos)
cargo run --release -p openlights-viewer -- --dump  # uma linha por pacote (script/grep)
cargo run --release -p openlights-viewer -- --universe 0 --values 0-15
```

Flags: `--bind IP`, `--port N`, `--universe N[,N]`, `--dump`, `--reply` (responde
ArtPoll e se anuncia como nó), `--values a-b`, `--hz N`, `--seconds N`. Binário:
`target/release/artnet-viewer`.

Licença: Apache 2.0 — ver `LICENSE`.
