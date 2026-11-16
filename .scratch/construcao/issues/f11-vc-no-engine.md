# F1.1 — VC no engine

Type: implement
Status: claimed
Blocked by: —

## Escopo

Modelo + operação da Virtual Console no engine: Button (Toggle/Flash/Blackout/StopAll), Slider (Level/Playback/Submaster/GlobalTransition), SpeedDial (com presets e `Factor`), Frame/SoloFrame (páginas), Label, Grand Master; injeção por tick como DMXSource. Entradas externas fora do v1 (mouse/teclado = UI). Ref.: `research/03-corpus-qxw.md` §2.3 · `research/05-arquitetura-engine-rust.md` §5.

## Notes

- **Spec pronta**: `notes/f11-semantica-vc.md` (313 linhas) — estado/ciclo de vida por widget, DMXSource por tick, Button (estados + flash), SpeedDial (`Factor` + multiplicadores persistentes), GM, blackout/panic/fade-and-stop-all, **correções à spec do protocolo** (§7) e **vetores V1–V7** com o `Legacy.qxw` real.
- **Decisões do Eric**: (1) o `Factor` do SpeedDial **multiplica o tempo** — intencional, replicar verbatim; (2) Level com `Monitor`+override **fora do v1** (fórmula registrada na spec).
- **Fidelidades obrigatórias** (§9): Submaster não escreve canal direto; disable/página não desligam o DMX do widget; flash de cena já rodando não cria fader; a transição global não persiste e **vaza ao apagar o slider** (TODO do fork, replicar); `setFadeInSpeed` do SpeedDial é persistente na função; `postLoad` re-atribui IDs inválidos/duplicados (importa pro protocolo).
- **A confirmar no oráculo**: o quirk do fade-and-stop-all (o `postRun` da cena re-escreve o fade-out por cima do timeout).

- **Fatia 1 (feita)**: orquestrador `mastertimer.rs` (start drena no mesmo tick com `write` imediato; stop → fade-out antes do tick de universo seguinte; `stop_all`; fontes Playback → Level → universos) + `vc.rs` (parse de Button/Slider/Frame/Label; Level com clamp Low/High e `AutoRemove` em LTP; Playback com contador de 5 + `adjustIntensity`; GlobalTransition alimenta o `Doc`) + `Scene.intensity` (`adjustIntensity`). **Vetores V1/V2/V4/V7 verdes** + caso inerte (`UINT_MAX`/Submaster).
- **Fatia 2a (feita)**: flash de cena (`Scene::flash/unflash` — prioridade `Flashing`, `ForceLTP`, cena já rodando = flash sem fader, como o fork; unFlash com fade de 20 ms) + **estados do botão** (`Inactive/Monitoring/Active` = 0/127/255 do webaccess). **V3 verde** + teste de estados.
- **Fatia 2b (pendente)**: SpeedDial (V5) + GM/blackout/panic/fade-and-stop-all/páginas (V6).
