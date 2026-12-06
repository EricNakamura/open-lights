# Distribuição (macOS)

O app é um binário Tauri 2 que já embute a UI (`ui/dist`). Não há servidor:
abrir pelo Finder não passa nenhum argumento.

## Gerar

Da raiz do repo:

```bash
npm --prefix ui install          # primeira vez
npx --prefix ui tauri build      # UI + app release + bundle (.app e .dmg)
```

O `tauri build` roda o `beforeBuildCommand` (`npm run build` em `ui/`).
Para só compilar o binário: `cargo build --release -p openlights-app --features custom-protocol`.

## Onde sai

```
target/release/bundle/macos/Open Lights.app
target/release/bundle/dmg/Open Lights_0.1.0_<arch>.dmg
```

O build é para a arquitetura da máquina (Apple Silicon → `aarch64`). Para um
`.dmg` universal: `npx --prefix ui tauri build --target universal-apple-darwin`
(exige os dois toolchains Rust instalados).

## Na primeira abertura (sem `--project`)

O bundle resolve o show nesta ordem:

1. `project=` em `~/Library/Application Support/OpenLights/state` (mesmo
   arquivo que o `./openlights` usa); caminho relativo vale do diretório do
   executável (`Contents/MacOS`);
2. o único `*.qxw` em `~/Documents`;
3. seletor nativo de arquivo (Cancelar sai sem janela, código 0).

O arquivo escolhido é gravado no `state`. Flags explícitas (`--fixtures`,
`--fixtures-lib`, `--scripts`, `--artnet-interface`, `--operate`) continuam
valendo; sem elas o release usa `~/Library/Application Support/QLC+/Fixtures`
como destino de gravação, a pasta de scripts embutidos do bundle
(`Contents/Resources/rgbscripts`) mais `.../QLC+/RGBScripts` para os scripts
Lua (o usuário ganha no mesmo nome) e a biblioteca de `QLC+.app` quando
instalada. Se o `.qxw` for inválido, aparece um
diálogo nativo com o erro do engine.

## Assinatura: ad-hoc

Este repositório **não tem identidade Apple no keychain**, então o `.app`/`.dmg`
sai com assinatura **ad-hoc** (`bundle.macOS.signingIdentity: "-"` no
`tauri.conf.json`) e **sem notarização**. A assinatura ad-hoc é válida no disco
(`codesign --verify --deep --strict` passa, identifier `org.openlights.app`),
mas não identifica um desenvolvedor:

- `spctl --assess --type execute --verbose "Open Lights.app"` → `rejected`
  (esperado: sem Developer ID);
- em outra máquina, o arquivo baixado ganha a marca de quarentena
  (`com.apple.quarantine`) e o Gatekeeper recusa o duplo clique com “não pode
  ser aberto porque o desenvolvedor não pode ser verificado” — é o aviso normal
  de app não notarizado, não “app danificado”;
- no seu Mac, gerado localmente, normalmente abre direto (sem quarentena).

Teste local de um `.dmg`/`.app` recebido:

```bash
hdiutil verify "target/release/bundle/dmg/Open Lights_0.1.0_<arch>.dmg"
codesign --verify --deep --strict --verbose=2 "Open Lights.app"
xattr -dr com.apple.quarantine "Open Lights.app"   # remove a quarentena
```

Ou, pelo Finder: botão direito no app → **Abrir** (o macOS oferece essa opção
para apps não verificados).

## Assinar e notarizar (quando houver conta)

Pré-requisito: certificado **Developer ID Application** no keychain e uma
credencial de notarização (`xcrun notarytool store-credentials ...`, ex. no
perfil `openlights-notary`). Nada disso está no repo.

1. Assinar o app com hardened runtime e timestamp:

   ```bash
   codesign --force --deep --options runtime --timestamp \
     --sign "Developer ID Application: <Nome> (<TEAMID>)" \
     "target/release/bundle/macos/Open Lights.app"
   codesign --verify --deep --strict --verbose=2 "target/release/bundle/macos/Open Lights.app"
   ```

   O CLI do Tauri também assina durante o `tauri build` se
   `APPLE_SIGNING_IDENTITY` (ou `bundle.macOS.signingIdentity`) apontar para o
   certificado; a notarização pode ser feita pelo Tauri com
   `APPLE_ID`/`APPLE_PASSWORD`/`APPLE_TEAM_ID` ou pelos passos manuais abaixo.

2. Empacotar e enviar para notarização:

   ```bash
   ditto -c -k --keepParent "target/release/bundle/macos/Open Lights.app" OpenLights.zip
   xcrun notarytool submit OpenLights.zip --keychain-profile openlights-notary --wait
   ```

3. Grampear o ticket no app (e no `.dmg`) para funcionar offline:

   ```bash
   xcrun stapler staple "target/release/bundle/macos/Open Lights.app"
   xcrun stapler validate "target/release/bundle/macos/Open Lights.app"
   ```

4. Regerar o `.dmg` depois do staple do app, e grampear o dmg também:

   ```bash
   xcrun stapler staple "target/release/bundle/dmg/Open Lights_0.1.0_<arch>.dmg"
   ```

Só depois do staple o app passa em `spctl --assess` numa máquina sem o
certificado instalado e abre por duplo clique sem o aviso do Gatekeeper.

## Limitações conhecidas

- **Só a arquitetura desta máquina** (`aarch64` no Apple Silicon). Um Mac Intel
  precisa do build `universal-apple-darwin` acima (ou de um build x86_64).
- **A biblioteca de fixtures do QLC+ não vai no bundle.** O app cria
  `~/Library/Application Support/QLC+/Fixtures` vazio e só usa a biblioteca do
  `QLC+.app` se ele estiver instalado. Num Mac limpo, fixtures cujo `.qxf` não
  existe aparecem como “sem def” (dá para criar/importar no SETUP); o engine e
  o show abrem normalmente.
- **Sem assinatura de desenvolvedor**: outra máquina exige botão direito →
  Abrir (ou remover a quarentena) na primeira execução.
