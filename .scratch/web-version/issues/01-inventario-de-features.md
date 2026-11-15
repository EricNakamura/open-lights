# Inventário de features para o faseamento

Type: research
Status: resolved

## Question

Produzir o inventário completo e agrupado de tudo que a paridade com o QLC+ LEGACY (4.14.x) **e com o fork** exige — lendo o código do fork e suas docs — estruturado para cortar em fases. Grupos: widgets da Virtual Console; funções (Scene, Chaser, EFX, Collection, RGBMatrix, Show, Sequence, Audio, Video); patch e gestão/edição de fixtures; monitores; I/O (artnet, E1.31, MIDI, OSC, dmxusb, enttecwing, hid, os2l, loopback, dummy…); show manager; settings; editor de fixtures; etc.

Para cada bloco: tamanho/complexidade aproximados no fork (arquivos/LOC), dependências, se é essencial para operação ao vivo num rig Art-Net de ≤2 universos, e o que é específico do fork vs upstream. Entregar também blocos candidatos a fase, sob a política estreito-e-fiel.

Documento em `.scratch/web-version/research/01-inventario-de-features.md`; ao resolver, `## Answer` aponta o documento.

## Answer

Inventário completo em [research/01-inventario-de-features.md](../research/01-inventario-de-features.md) (520 linhas, medido no **working tree** do fork, não no `HEAD` — há 27 arquivos de VC não commitados que contam como paridade).

**Gist**

- **Alvo**: ~198k LOC de produto C++/Qt (engine 52k + áudio 7k + UI 86k+17k de `.ui` + 18 plugins 38k + webaccess 8.5k + editor de fixtures 4.6k) + ~40k de testes. Dados reusados: 1.730 `.qxf`, 43 `.qxi`, 13 templates de modificador.
- **Inventário agrupado**: engine em 10 blocos (E1–E10), I/O plugin por plugin com capabilities medidas, UI em 10 blocos (C0–C9), dados, `webaccess`, `hotplugmonitor`, testes, empacotamento. Cada linha com arquivos/LOC, dependências, essencialidade para o rig Art-Net ≤2 universos (`Sim`/`Não`/`Cond.`) e origem (`fork`/`upstream`/`ambos`).
- **Achados que mudam o plano** (§7): o fork **permite sobrepor endereços DMX** (primeira fixture é primária); o motor de RGB script é **LuaJIT** (`rgbscript.cpp` QtScript não é mais compilado, só `sine.lua` + `test_script.lua` acompanham); RGBMatrix a 50 Hz com **fase contínua + `SpeedMultiplier`** no `.qxw`; fades nunca são 0 (`fadeout = MasterTimer::tick()`) e cenas usam `CrossFade`/`preGMValue`; **transição global** por `Doc::globalTransitionTime()`; **autoconfiguração Easy Art-Net** (unicast por universo, mesma sub-rede, nunca sobrescreve IP do usuário); a aba Fixtures foi reescrita (patch matrix + tabela inline + inspector) e o editor de fixtures entrou no app com reload a quente de `.qxf`; `Script` no 4.x é **lista de comandos** (inclui `systemcommand`), não JavaScript.
- **Essencial ao vivo** (§8): engine/tempo/universos/patch/Art-Net out → **Scene** → **VC núcleo** (Frame/SoloFrame, Button, Slider, Label, GrandMaster, páginas, teclas, modos) → **`.qxw` round-trip** → blackout/panic → **Chaser + Cue List** (quase sempre) → **Simple Desk** (rede de segurança) → **Monitor** (setup/diagnóstico). Condicionais por rig: EFX, RGBMatrix, Show, grupos, DMX dump, editor de fixture. Faseável: demais plugins, perfis/feedback, RDM, Script, áudio/vídeo, i18n, webaccess, `.d4`, remap.
- **Blocos candidatos a fase** (§9): **F0** alicerce/oráculo/Art-Net (sem UI, ≈20k LOC de referência) · **F1** Scene + VC núcleo · **F2** Chaser/Collection/Cue List/Simple Desk · **F3** patch e fixtures completos · **F4** Monitor/ diagnóstico · **F5** EFX + XY Pad · **F6** RGBMatrix Lua + Animation · **F7** Shows · **F8** Scripts + áudio · **F9** entradas externas/plugins restantes/utilidades. Cada uma com gate no harness; F0–F2 são o núcleo irreduzível e o corte exato é do ticket 04.

**Insumos para outros tickets** (§10): o corte depende de **quais tipos de função os rigs do Eric usam ao vivo** (Chaser/Cue List, EFX, RGBMatrix, Show) — insumo para o 04; os **scripts `.lua` pessoais** e os `.qxw` reais faltam no acervo — insumo para o 03; captura de features que não geram DMX (Monitor, patch, editor) precisa de gate por estado serializado, não por DMX — insumo para 02/05.

**Ressalva**: sem remote do upstream, "upstream" = commit `f442b9882` (último commit do Massimo Callegari no checkout), não o QLC+ de hoje.
