# Referência: tokens, copy e estrutura (arquivo de design — ver `docs/design.md`)

Extração feita em 22/nov/2026 para a implementação não precisar re-derivar nada do design.

## Pipeline de render (regenerar para comparar)

Os XMLs são VectorDrawables Android. Conversão + render usados na leitura da referência:

1. `research/tools/d2svg.py` converte o VectorDrawable em SVG (cores AARRGGBB→RRGGBBAA, grupos com transforms, clip-paths, sweep gradient do color wheel aproximado em 64 fatias):

```bash
python3 research/tools/d2svg.py "/Users/ericbafa/orca/workspaces/open-lights/bakekujira-design-archive/ui_ux/referencia.xml" referencia.svg
python3 research/tools/d2svg.py "/Users/ericbafa/orca/workspaces/open-lights/bakekujira-design-archive/ui_ux/01 · LIVE.xml" live.svg
```

2. Chrome headless renderiza cada quadro (viewBox recortado por quadro, 2× para leitura):

```bash
CHROME="/Applications/Google Chrome.app/Contents/MacOS/Google Chrome"
# ex.: quadro 01 (x 0..1920 do canvas; y 0..1126)
# header do SVG: <svg width="3840" height="2252" viewBox="0 0 1920 1126">
"$CHROME" --headless --disable-gpu --hide-scrollbars --force-device-scale-factor=1 \
  --screenshot=board.png --window-size=3840,2252 "file://$PWD/board.svg"
```

Quadros do `referencia.xml` (canvas 6000×2326): linha 1 em y=0 (x: 0 / 2040 / 4080), linha 2 em y=1150 (mesmos x). Captions em y≈0 e y≈1154.

- `01 · LIVE` (0,0) · `02 · PROGRAMMER · EDIT` (2040,0) · `03 · BLIND` (4080,0)
- `04 · SETUP · SIMPLES` (0,1150) · `05 · SETUP · TÉCNICO` (2040,1150) · `06 · SETUP · MODAIS` (4080,1150)

`/Users/ericbafa/orca/workspaces/open-lights/bakekujira-design-archive/ui_ux/01 · LIVE.xml` é export intermediário (painéis com ids/nomes antigos, pitch da grade diferente) — **não usar**.

## Tokens (extraídos do `.figcraft`)

**Cores**
| Papel | Hex |
|---|---|
| Fundo do app / canvas | `#121418` |
| Superfície (header, pools, cards) | `#1B1E24` |
| Controle (botões, pills, faders, tabela) | `#22262E` |
| Controle elevado / track | `#232730` |
| Trilho / divisórias internas | `#333842` |
| Borda hairline | `#2A2E37` |
| Campo/borda escura (célula vazia, inputs) | `#14171C` / `#171A20` |
| Texto forte (nomes, valores) | `#E6E8EC` |
| Texto de rótulo de botão | `#C8CCD4` |
| Rótulo de seção (uppercase) | `#9AA1AD` |
| Muted (metas, hints, disabled) | `#6E7683` |
| Hover/sutil | `#4A4F58` |
| Verde de operação | `#00E5A0` (+20% `#3300E5A0`, +10% `#1A00E5A0`) |
| Vermelho de alerta/blind/pisco | `#FF4D4D` (+12% `#1FFF4D4D`) |
| Âmbar de edição/store | `#FFB020` (+20% `#26FFB020`) |
| Extremos de swatch | `#FFFFFF` · `#9E9E9E` · `#D9D9D9` |

Swatches CORES (C01→C18): `#FFFFFF #FFE9C4 #FFD08A #FF9F45 #FF6B2C #FF3B30 #E0245E #C724B1 #7B2FF7 #3D5AFE #2979FF #00B0FF #00E5A0 #00C853 #AEEA00 #FFEB3B #FFC400 #9E9E9E`.

**Tipografia**
- **Inter** (UI): rótulos 10px uppercase letter-spacing 10%; nomes 11px; títulos 13/15px; `+` 18px.
- **JetBrains Mono** (valores): 9px (valores da tabela/régua), 10px (tempos/hints), 11px (DMX OUT), 14px (BPM), 16px (títulos de modal).
- Raios: 3/4/5/6/8/10.

## Inventário das telas (estrutura do `.figcraft`, ids p/ referência)

### 01 · LIVE — operação normal (drawer fechado)
- Header #57 (h60, `#1B1E24`, hairline): left #59 (SETUP #62), modo #60 (`#14171C` r8, pills LIVE #64 ativa `#00E5A0` / EDIT #65), right #61 (BPM #68, Master #69: label + track #74 rail/level/thumb + valor verde, BLACKOUT #70).
- Body #58: **Pools** #80 (280px): sec grupos #83 (6 botões 2×3, 124×32), sec cores #84 (18 swatches 36×36, 6×3), sec posicoes #85 (6 linhas 254×30). **Workspace** #81: Grid area #90 (head `PLAYBACK · PÁGINA 1` + meta `12/48 CENAS`; grade #166: células 132×80, 11 colunas, pitch 139,6×190, 3 linhas visíveis), Faders #91 (head `BANCADAS · FADERS` + meta `8 BANCADAS`; 8 colunas 181px: nome, valor, track 28×240 rail 6px/level/thumb 26×16, botão FLASH/GO/TOGGLE 181×30), Drawer #92 colapsado (24px: `NENHUM APARELHO SELECIONADO` + `0 SELECIONADOS`). **Dock** #82 (80px): STORE #86, UPDATE #87, CLEAR #88, BLIND #89 (58×60, r8, ícone + rótulo 10px).
- Estados: célula com cena = fundo verde translúcido + borda `#00E5A0` (número, nome 11px branco, tempo 9px verde); vazia = borda tracejada `#333842` + `+` central; PISCO = variante vermelha.

### 02 · PROGRAMMER · EDIT — alteração manual, STORE armado, drawer aberto
- Diferenças do 01: EDIT pill ativa (âmbar), Workspace com contorno âmbar, FRONTAL selecionado no pool (contorno âmbar), DOWN CENTER selecionado, célula `GRAVAR AQUI` tracejada âmbar no primeiro slot vazio, STORE do dock aceso (âmbar), fader FRONTAL com nome/valor/handle vermelhos (valores alterados), Drawer #1092 (220px): seleção #1117 (SELECIONADOS · 4 + linhas `FRONTAL 1..4` com badge `P`), DIMMER #1118 (dial com arco + input `224` + hint `88% · 0-255`), PAN/TILT #1119 (pad + `128 / 096`), COLOR #1120 (roda de matiz + swatch `#FF7A2F` + sliders R/G/B/W: 255/122/46/0), TEMPO #1121 (`FADE 2.0s` / `DELAY 0.0s` + botões `128` `C`), DMX OUT #1122 (`001  224` … `006  000`), store chip #1124 (âmbar: `STORE ARMADO` + `clique numa célula do console para gravar`).
- Grade reflui: Grid area 1556×476, Faders 1556×320, Drawer 220.

### 03 · BLIND — saída congelada, edição invisível
- Workspace com contorno vermelho; BLIND do dock aceso (vermelho); status bar: `BLIND ATIVO · NADA VAI PARA A SAÍDA DMX` (vermelho) + `SAÍDA CONGELADA` à direita.

### 04 · SETUP · SIMPLES
- Header #2273: `← VOLTAR AO SHOW` (verde), chip `SHOW | Culto_Domingo_Noite`, toggle `SIMPLES`/`TÉCNICO`, `● SAÍDAS DMX / REDE` (verde).
- Library #2291 (320px): search, dropzone `+ IMPORTAR .GDTF / .QXF` (`ou arraste arquivos aqui`), `GENÉRICOS RÁPIDOS 6` (Par LED RGB 3ch, Par LED RGBW 4ch, Par LED RGBW 7ch, Dimmer/Fresnel 1ch, Máquina de Fumaça 1ch, Strobo 2ch — cada com `+`), `BIBLIOTECA DO SHOW 4` (Par LED RGBW/Genérico/7ch, Beam 7R/Robe/16ch, Wash LED 19x15W/Clay Paky/24ch, Strobo LED 3000/Genérico/2ch).
- Patch area: `APARELHOS PATCHEADOS` + meta `15 APARELHOS · 83 CANAIS · UNIV 1`; card expandido `4x | Par LED RGBW | Grupo: Palco | Univ 1 • Canais 001–028` com `LOCATE ATIVO` (verde), `DIP SWITCH` (âmbar), `AJUSTAR ▴`; `GUIA DE ENDEREÇAMENTO FÍSICO` (4 unidades `#1 Visor: A001` … `#4 Visor: A022`, cada com `TESTAR`); `DIP SWITCH · UNIDADE #1` (`dip 1–9 = endereço binário · dip 10 = modo`, chaves 1–10, `A001 = DIP 1 ON`).
- Cards colapsados: `6x Par LED RGB · Grupo: Frente · 029–046`, `2x Beam 7R · Aéreo · 047–078`, `1x Máquina de Fumaça · Piso · 079`, `2x Strobo · Piso · 080–083` (ações `TESTAR / LOCATE` + `AJUSTAR ▾`).
- Régua (Ruler #2382): tabs `UNIVERSO 1/2/+ NOVO UNIVERSO`, `CANAIS USADOS: 83 / 512 (429 LIVRES)`, zoom `– 100% +`, ticks 001–512 (a cada 32), blocos `4x RGBW 7ch` (verde) / `6x RGB 3ch` / `2x Beam 7R` + tags (`Haze`, `2x Strobo`), legenda `Palco 001–028` (verde) `Frente 029–046` (amarelo) `Aéreo 047–078` (azul) `Piso 079–083` (cinza).

### 05 · SETUP · TÉCNICO
- Header: iguais + `SEM SAÍDA` ao lado do botão de saídas.
- Barra de lote #2998 (contorno âmbar): `2 SELECIONADOS`, `INVERTER PAN`, `INVERTER TILT`, `TROCAR MODO DMX`, `REENDEREÇAR SEQUENCIAL`, `EXCLUIR` (vermelho), hint `esc para limpar a seleção`.
- Tabela: colunas `cb | FID | NOME | FIXTURE / MODO | PATCH (UNIV.CH) | CANAIS | INV PAN | INV TILT | SWAP P/T | CURVA DIMMER | AÇÕES`; linhas 101–115 (Par RGBW 01–04 · 7ch · 1.001/1.008/1.015/1.022; Par RGB 01–06 · 3ch · 1.029…1.044; Beam 7R 01–02 · 16ch · 1.022/1.063; Haze 01 · 1ch · 1.079; Strobo 01–02 · 2ch · 1.080/1.082); selecionadas 102/103 com contorno âmbar; patch `1.022` do Beam 7R 01 em vermelho (conflito); `INV PAN` do 111 marcado (ciano).
- Alerta #3550: `CONFLITO DMX DETECTADO NOS CANAIS 022–028.` + `Beam 7R 01 sobrescreve Par RGBW 04.` + `RESOLVER AUTOMATICAMENTE` (vermelho); régua com bloco `Beam 01 · 022` vermelho, `CANAIS USADOS: 69 / 512 (443 LIVRES) · 1 CONFLITO`.

### 06 · SETUP · MODAIS (+ popover)
- **Modal A · SAÍDAS DMX / REDE** (680×298): `Cada universo interno do show é enviado para uma saída física ou de rede.`; tabela `UNIVERSO INTERNO | PROTOCOLO | DESTINO / INTERFACE | STATUS`: `Univ 1 · Auto USB-DMX · Enttec Open DMX · ● Transmitindo 40Hz`; `Univ 2 · Art-Net · 2.255.255.255 · Sub-Net 0 · Univ 0 · ○ Offline` (linha esmaecida); `FECHAR` / `APLICAR` (verde).
- **Modal B · SEU PALCO ESTÁ PRONTO!** (480×325): `Como deseja começar?`; card selecionado (âmbar): `▲ GERAR CONSOLE AUTOMÁTICO` com bullets `Pools de grupos: Palco, Frente, Aéreo, Piso` · `Um fader de Master Dimmer para cada grupo` · `4 cenas: Branco Quente, Azul Culto, Roxo/Magenta, Strobo Rápido`; card `COMEÇAR COM TELA LIMPA` + `Mantém só os pools de grupos e deixa a grade do console vazia para montagem manual.`
- **Popover ADICIONAR FIXTURE** (280×578, borda âmbar): título + `Par LED RGBW · 7 ch`; `QUANTIDADE` (`– 1 +`); `GRUPO DE DESTINO` (`Palco`); `ENDEREÇO INICIAL (AUTO-PATCH)` (`1.029`) + hint `próximo bloco livre · 6 canais reservados`; `CANCELAR` / `ADICIONAR`.

## Observações / divergências

- Copy: "APARELHOS **PATCHEADOS**" é typo do design → usar **"PATCHADOS"** (decisão 6 do mapa).
- `Visor: A001` = endereço de DMX do nó (display do Interface); `A001 = DIP 1 ON` = menor bit do endereço; `dip 10 = modo` (Easy Art-Net).
- `PÁGINA 1` / `48 CENAS`: v1 é apresentação (numeração sequencial, sem paging real) — issue 12.
- `CANAIS USADOS 83` do quadro 04 vs `69` do 05: cenários diferentes com/sem conflito (não é inconsistência).
- O `.figcraft` não usa instâncias de componente (só FRAME/RECTANGLE/TEXT) — os componentes React saem da nomeação do arquivo (Pools/Grid area/Faders/Drawer/Dock/Library/Patch area/Ruler).
- Cores de legenda de bloco na régua: verde/amarelo/azul/cinza determinísticos por bloco (não vêm do engine) — associação livre na v1.
- Os renders usados para leitura: temp do brainstorm (regeneráveis pelo pipeline acima); sem PNG commitado.

## Semântica do fork (para E2)

- `<Palette ID Type Name Value [Fanning FanLayout FanAmount FanValue]/>`; `Type` = `Dimmer|Color|Pan|Tilt|PanTilt|Shutter|Gobo|Zoom|Position3D` (no C++ é bitfield `1<<0..`; preservar representação no round-trip).
- `Value`: `Color` = `#rrggbb` ou `#rrggbbwwaauv` (13 chars: rgb+WAV); `Pan/Tilt/Dimmer/Zoom` = número; `PanTilt`/`Shutter` = `a,b`; `Position3D` = `x,y,z`.
- `valuesFromFixtures(doc, fixtures)` (`qlcpalette.cpp:310`): Dimmer → master intensity + dimmers de head; Color → `rgbChannels`/`cmyChannels` por head + White/Amber/UV; Pan/Tilt/PanTilt → `positionToValues(degrees)`; fanning (layouts X/Y/Z asc/desc/centered, amount, value) usa posições do Monitor — **não entra na v1** (issue 11).
- Grupos: `FixtureGroup` (heads com x,y,fixture,head ordenados por y,x) e `ChannelsGroup` (pares fixture,canal) — o pool GRUPOS usa `FixtureGroup`; `ChannelsGroup` fica para quando o fork/corpus pedir.
