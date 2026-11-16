# F1.6 — Tauri shell

Type: implement
Status: done
Blocked by: F1.4

## Escopo

App Tauri: engine numa thread dedicada + UI React no webview, token de sessão,
load/save de projeto, patch mínimo Art-Net, App Nap neutralizado. Ref.: `research/05-arquitetura-engine-rust.md` §9 · `research/06-protocolo-ui-engine.md`.

## Notes

- **Host extraído para lib** (`crates/cli/src/lib.rs`): `spawn_host(HostConfig)` sobe
  o `MasterTimer` + `ProtocolServer` + Art-Net numa thread e devolve `HostHandle`
  (porta efêmera + `stop()`). O `serve` do CLI virou uma casca sobre isto.
  O `MasterTimer` **não é `Send`** (VMs Lua) — ele é construído **dentro** da
  thread; o chamador só valida o projeto antes de subir.
- **App** (`crates/app`): `tauri 2` + `tauri-build`; janela criada em setup com
  `initialization_script` injetando `window.__OPENLIGHTS__ = {port, token, project}`
  antes do primeiro script da página (a UI prefere isto à query string).
- **Token**: 128 bits do relógio + pid, por launch (loopback, 1 operador); o
  handshake exige o token e o servidor loga `cliente conectado (control|observer)`.
- **App Nap** (macOS): `NSProcessInfo.beginActivityWithOptions(UserInitiatedAllowingIdleSystemSleep)`
  segurado pelo tempo de vida do processo (objc2/objc2-foundation).
- **Patch mínimo Art-Net**: `configure_artnet` lê o `<Output Plugin="ArtNet">` do
  `.qxw` (outputIP/outputUni/transmitMode; `Name` quando é IP) e transmite
  `Full` nos universos patcheados — é o caminho de produção do app.
- **Verificado**: `openlights-app --project Legacy.qxw --fixtures … --scripts … --operate`
  → engine em porta efêmera + janela; o webview carregou a UI e conectou
  (`cliente conectado (control)`), Art-Net em `[0]`.
- **Fora do v1**: ícone/certificação de bundle, diálogo de arquivo nativo
  (`engine.load_project` aceita caminho do shell), autoconfig por ArtPoll.
