# Scripts de matrizes RGB (issue #1)

> Porte do catálogo de efeitos do QLC+ para Lua no Open Lights e distribuição
> embutida no app. Nada de novo no protocolo.

## Pergunta

"Preciso mais script para utilizar nas matrizes, tanto script para matrizes
quadradas, matrizes em linha e matrizes em colunas." (issue #1)

Decisões do Eric: portar o catálogo do QLC+ (não inventar efeitos novos) e
embutir os scripts no app (`Repo + embutidos`).

## Onde vivem

- `resources/rgbscripts/*.lua` — fonte no repo.
- `crates/app/tauri.conf.json` → `bundle.resources` copia para
  `Contents/Resources/rgbscripts/` no `.app`.
- O `--scripts` aceita vários diretórios separados pelo separador do sistema
  (`:` no Unix); o cache carrega na ordem e o último ganha no mesmo nome.
  Embutidos primeiro, `~/Library/Application Support/QLC+/RGBScripts` depois.
- `crates/app/src/main.rs` (`dev_dirs`/`release_dirs`) e o `./openlights`
  montam essa lista; `crates/cli/src/lib.rs::load_scripts` divide os caminhos.

## Portados (13, `apiVersion = 2`)

Linha/coluna: `Fill`, `Stripes`, `One By One`, `Even/Odd`, `Opposite`,
`Random Row`, `Random Column`, `Random Fill Row`, `Random Fill Column`,
`Waves`.
Quadrado: `Gradient`, `Fill From Center`, `Squares From Center`.

O `step` virou **fase contínua** (0..1) em todos. Efeitos que no QLC+ eram
inteiros/estado agora são determinísticos: `Random *` usa uma permutação
Fisher–Yates com semente fixa (mesma ordem no preview e no run, cobre todas as
linhas/colunas).

Fora do escopo: `balls`, `fireworks`, `flyingobjects`, `circles`, `circular`,
`plasma`, `starfield`, `snowbubbles`, `marquee`, `alternate`, `blinder`,
`noise`, `lines`, `strobe`, `sinewave` (estado pesado ou API v3 de cores, que
o engine ainda não chama).

## Verificação

- `crates/engine/tests/rgb_scripts.rs`: cada script carrega pelo nome, ciclo
  > 0, renderiza `height × width` válido em 8×8, 8×1, 1×8 e 5×3 em quatro
  fases; `Fill`/`Random Fill *` terminam cheios e `Random Row/Column` visitam
  cada faixa uma vez por ciclo.
- `crates/cli/src/lib.rs`: `--scripts a:b` carrega os dois diretórios na ordem.
- `rgbmatrix_create` grava os `<Property>` declarados pelo script; o estado da
  matriz mescla os defaults mesmo sem `<Property>` (matrizes antigas) e leva o
  descritor (`kind`, `values`) para a UI: `list` vira dropdown, `range`/`float`
  virão campo numérico e o resto texto.
- Prévia a 50 ms com o tempo real decorrido e o `effective_speed` (Speed
  Master/fader), não mais passo fixo de 120 ms.
- Gates: `cargo test --workspace` verde; UI 214; `tsc -b` limpo; bundle ok.

## Limitação

O preview continua sem simular `ControlMode`/cor de passo — o aviso na própria
prévia diz isso.
