# 01 — E1: Direct Store, Quick Update e hotkeys de mão esquerda

Type: task
Status: done

## Relatório — 01/dez/2026

- **Direct Store**: com STORE armado, clicar num fader vazio da bancada grava o
  programmer e vincula a cena ao fader em um passo (`console.store_to_fader`,
  modo `create_new`); fader ocupado por cena abre confirmação inline
  **Merge** (Enter) / **Overwrite** / **Cancelar**. O nome sai do engine
  (`smart_scene_name`: grupo que contém a seleção ou a primeira fixture + `#N`).
- **Drag-and-drop**: o número da célula de função é a alça de arraste (o corpo
  continua livre para a seleção em caixa da issue 15) e o botão do grupo é
  arrastável. Soltar num fader manda `console.set_fader` direto: função →
  `intensity`, grupo → `group` (Group Master). `FaderConfigModal` segue no
  clique direito e ganhou o modo **Group Master**.
- **Group Master**: novo `ConsoleFaderMode::Group` persistido em
  `<Fader Slot Group Mode="group"/>`; o runtime reaproveita `set_group_master`
  (máscara `Flashing`), nasce em 255 (sem master) e não muda a saída ao ser
  criado.
- **UPDATE rápido (U)**: o engine rastreia `active_edit_target` (última cena
  disparada por `start_function`/`programmer.load_scene`) e expõe em
  `programmer.state`. `programmer.update_active { target_function_id?, merge? }`
  resolve alvo explícito → cena carregada → última disparada, grava os valores
  staged, recarrega a cena e limpa o programmer. `reload_scene` agora também
  atualiza a cena **rodando** (`Scene::update_values`, crossfade de 0 ms a
  partir do valor corrente), então a saída não pisca. A tecla U arma o banner
  “Update: Cena X — Enter p/ confirmar, Esc p/ cancelar”.
- **Hotkeys** (`useConsoleHotkeys`, montado no `Shell`): 1–9 seleciona os
  primeiros grupos (Shift soma), L Locate (toggle), C Clear progressivo (2º
  toque rápido ou Shift+C limpa a seleção), S arma STORE, U arma UPDATE,
  B alterna Blind (LIVE/EDIT) e Espaço faz Tap Tempo (ou GO numa cue list
  focada; botão focado mantém a ativação por teclado). Ignora
  input/textarea/select/editável, modal da própria tela e o modo de
  configuração de teclas; no modo Atalhos as teclas do mapa do usuário vencem.
- **Arquivos**: `packages/protocol/src/{schema,dispatch}.rs` + `README.md`,
  `packages/engine/src/{workspace,edit,mastertimer,programmer}.rs`,
  `apps/cli/src/lib.rs`, `ui/src/{protocol,store}.ts`,
  `ui/src/console/{ConsoleContext,Shell,ShowScreen,SideDock}.tsx`,
  `ui/src/console/useConsoleHotkeys.ts`, `ui/src/console/bank/{Bank,FaderConfigModal}.tsx`,
  `ui/src/console/grid/{PlaybackGrid,drag,unbind}.ts`, `ui/src/console/pools/Pools.tsx`
  (+ testes).
- **Verificação**: `cargo test --workspace` → engine 179, protocol 34, cli
  30+2, artnet 32, conformance 10; `npm --prefix ui test` → 133;
  `npx tsc -b` limpo; `npm --prefix ui run build` ok.
- **Gotchas**: a alça de arraste fica no número da célula para não quebrar a
  seleção em caixa; o Group Master nasce em 255 para não derrubar o grupo ao
  criar o fader; `ConsoleFaderInfo.function` virou `Option<u32>` (Group Master
  usa `group`).
- **Próximo**: validar no app real (S + clique no fader vazio, arrastar grupo,
  U → Enter numa cena rodando e as teclas 1–9/L/C/S/B/Espaço).

## Escopo

Direct Store no fader, drag-and-drop para a bancada, UPDATE rápido com alvo
rastreado e mapa global de hotkeys — sem redesenhar o layout do console.
