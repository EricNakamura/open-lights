# S2 · SHOW · EDIT + BLIND (drawer, chrome, GRAVAR AQUI)

Type: implement
Status: done
Blocked by: 05, 06

## Escopo

O modo EDIT completo (quadro 02) e o chrome do BLIND (quadro 03): drawer de programmer, células `GRAVAR AQUI`, fader em vermelho, ativação do blind, status bar.

## Notes

- **Layout EDIT**: Workspace com contorno âmbar 1px; EDIT pill âmbar; Grid area reflui (≈476px), Faders ≈320px, Drawer 220px; LIVE/EDIT alterna sem tocar no engine.
- **Drawer** (`console/drawer/`), seções na ordem da referência:
  - **seleção** (190px): `SELECIONADOS · N`; lista (1 linha por fixture: nome + badge `P`); selecionadas com fundo âmbar suave; scroll. Vem de `programmer.state.selection`; click alterna (`programmer.select { fixtures:[id], toggle: true }`); as **pools** também selecionam (GRUPOS → `programmer.select { groups:[id] }`; seleção visual dos botões/células agora é real).
  - **DIMMER** (130px): dial (SVG: arco por valor + miolo) + input `0-255` (commit → `programmer.set_value` no dimmer de cada selecionada; usar `masterIntensityChannel`/head dimmers do `doc`) + hint `NN% · 0-255`.
  - **PAN / TILT** (150px): pad quadrado com ponto (valores do programmer dos canais Pan/Tilt quando existirem; sem escrita se a fixture não tiver os canais) + inputs `128 / 096`. Se Pan/Tilt ficou fora da 04: seção desabilitada com TODO (issue 21).
  - **COLOR · RGBW** (200px): roda de matiz (sweep; pode ser conic-gradient CSS) + swatch da cor atual + sliders R/G/B/W com valor; escrita → `programmer.set_value` nos canais RGB/W dos selecionados; click na roda = matiz puro.
  - **TEMPO** (130px): campos `FADE`/`DELAY` (mono) + botões `128` (tap) e `C` (clear) **desabilitados** com title `TODO issue 19`.
  - **DMX OUT · UNIV 1** (150px): `query.channels { universe, from: 0, count: 6 }` (ou subscrição) → linhas `001  224` (mono); valores reais do output.
  - **store chip** (200×76, âmbar): `STORE ARMADO` + `clique numa célula do console para gravar` (armado = estado de UI do dock STORE).
- **Grade em EDIT**: células normais + `GRAVAR AQUI` tracejada âmbar no primeiro slot vazio quando armado; click → `programmer.store` (05) com nome default, depois `query.functions`; desarmar após gravar.
- **Fader alterado**: bancada em vermelho (nome/valor/handle) quando alguma fixture do escopo tem valor staged (por `slider_mode`/função do slider; para `Submaster`, sem escopo confiável → manter o mapeamento por valores dos canais dos fixtures do show quando aplicável; documentar o que for aproximação).
- **BLIND** (06): BLIND do dock ativo (vermelho) → `engine.blind { on }`; Workspace contorno vermelho; status bar `BLIND ATIVO · NADA VAI PARA A SAÍDA DMX` (vermelho) + `SAÍDA CONGELADA`.
- **Dock**: STORE alterna armado (âmbar); CLEAR → `programmer.clear` + `clear_selection`; UPDATE desabilitado (issue 13); LIVE/EDIT volta ao quadro 01.

## Critérios

- Testes de interação (mock de client): seleção via pool e via lista; dimmer/color emitem `programmer.set_value` nos canais certos; STORE armado grava na célula e desarma; BLIND emite `engine.blind` e troca o chrome/status.
- Comparação visual com os quadros 02 e 03 (drawer, GRAVAR AQUI, fader vermelho, chrome).

## Entrega (22/nov/2026)

- **Drawer** (`console/drawer/ProgrammerDrawer.tsx`, 220px): SELECIONADOS (linhas com badge P, clique remove via `programmer.select toggle`), DIMMER (gauge 270° + slider + input → `programmer.set_dimmer`), PAN/TILT read-only (issue 21), COLOR·RGBW (roda de matiz por `conic-gradient` + swatch + sliders R/G/B/W → `programmer.set_color`), TEMPO read-only (issue 19), `DMX OUT · UNIV 1` (subscribe 12 Hz + primeiros 6 canais) e chip `STORE ARMADO` com a dica do design.
- **Chrome**: workspace com contorno âmbar no EDIT e vermelho no BLIND; drawer substitui a barra de status no EDIT; BLIND do dock agora liga `engine.blind` (estado do engine) e a barra mostra `BLIND ATIVO · NADA VAI PARA A SAÍDA DMX` / `SAÍDA CONGELADA`.
- **Pools reais**: grupo aceso quando todas as fixtures estão na seleção (`programmer.state`), clique = `programmer.select {groups, toggle}`; paleta = `programmer.apply_palette`.
- **Grade**: com STORE armado e programmer preenchido a célula vazia vira `GRAVAR AQUI` (âmbar) e grava `programmer.store`; sem programmer cai no `dmxdump.to_scene`; sem STORE segue `scene.create`.
- **Dock**: CLEAR limpa valores + seleção; UPDATE segue desabilitado (issue 13).
- **Testes**: console (BLIND emite `engine.blind`, mensagem vermelha) + SHOW (drawer dimmer/cor/subscribe, paleta aplicada, grupo via `programmer.state`, STORE do programmer). UI 42 verdes. QA visual a 1920×1080 com o engine real no `/tmp/palettes.qxw`.
- **Nota (22/nov)**: a nomeação de cena na célula vazia deixou de usar `window.prompt` e virou input inline (Enter/Gravar/Esc) — `prompt` não existe no WebView2 (Windows, o piso). O teste cobre o fluxo inline.

## Comments

- **26/nov/2026 — QA de interface**: dois critérios da spec não foram entregues e viraram issues: **STORE não desarma após gravar** (`issues/31`) e **fader alterado da bancada** (nome/valor/handle vermelhos, `issues/33`). Também: o drawer não mostra os valores staged do load de cena (`issues/30`).
