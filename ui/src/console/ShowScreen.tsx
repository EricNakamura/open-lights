//! SHOW · LIVE/EDIT (quadros 01/02/03): pools, grade de cenas, bancadas e
//! drawer do programmer (EDIT) ou barra de status (LIVE). Blind vem do engine;
//! o chrome do workspace fica âmbar no EDIT e vermelho no BLIND.
//!
//! A bancada tem uma alça de resize (arraste ou setas) com altura lembrada
//! **por modo** — no EDIT ela começa menor para as 3 linhas de playback caberem.
//! O palco 2D é um PiP sobre a grade (issue 02), aberto pela BuskBar ou pela
//! tecla V, com aberto/tamanho/posição lembrados por modo.

import { useCallback, useEffect, useRef, useState, useSyncExternalStore } from "react";
import type { EngineClient, FixtureInfo, ProgrammerValue } from "../protocol";
import { AppStore, type AppState } from "../store";
import type { MidiTarget } from "./midi/MidiManager";
import { BUSK_TIMINGS, buskFadeMs, type BuskTiming } from "../lib/music";
import { Bank } from "./bank/Bank";
import { useConsole, type ConsoleMode } from "./ConsoleContext";
import { ProgrammerDrawer } from "./drawer/ProgrammerDrawer";
import { PlaybackGrid } from "./grid/PlaybackGrid";
import { loadView, saveView, type ConsoleView } from "./grid/view";
import { EfxEditor } from "./modals/EfxEditor";
import { MatrixEditor } from "./modals/MatrixEditor";
import { Pools } from "./pools/Pools";
import {
  STAGE_MARGIN,
  STAGE_SIZES,
  StagePanel,
  type StagePosition,
  type StageSize,
} from "./stage/StagePanel";
import { StatusBar } from "./StatusBar";

const BANK_MIN = 160;
const BANK_MAX = 620;
/// Altura padrão da bancada por modo (a referência tem a bancada menor no EDIT).
const BANK_DEFAULT: Record<ConsoleMode, number> = { live: 300, edit: 200 };
/// Uma assinatura por conexão (issue 06): o maior período pedido (15 Hz do
/// palco) vale também para o DMX OUT do drawer.
const STREAM_HZ = Math.max(15, 12);
const noopSubscribe = () => () => {};

function bankKey(mode: ConsoleMode) {
  return `openlights.bankHeight.${mode}`;
}

function storedBankHeight(mode: ConsoleMode): number {
  const stored = Number(localStorage.getItem(bankKey(mode)));
  if (Number.isFinite(stored) && stored >= BANK_MIN) {
    return Math.min(stored, BANK_MAX);
  }
  return BANK_DEFAULT[mode];
}

function stageKey(mode: ConsoleMode, field: "open" | "size" | "pos") {
  return `openlights.stage.${field}.${mode}`;
}

/// Palco fechado por padrão (issue 02).
function storedStageOpen(mode: ConsoleMode): boolean {
  return localStorage.getItem(stageKey(mode, "open")) === "1";
}

function storedStageSize(mode: ConsoleMode): StageSize {
  const stored = localStorage.getItem(stageKey(mode, "size"));
  return stored !== null && stored in STAGE_SIZES ? (stored as StageSize) : "medium";
}

function storedStagePos(mode: ConsoleMode): StagePosition {
  try {
    const parsed = JSON.parse(localStorage.getItem(stageKey(mode, "pos")) ?? "");
    if (Number.isFinite(parsed?.right) && Number.isFinite(parsed?.bottom)) {
      return { right: parsed.right, bottom: parsed.bottom };
    }
  } catch {
    /* sem memória: canto inferior direito */
  }
  return { right: STAGE_MARGIN, bottom: STAGE_MARGIN };
}

export function ShowScreen({
  store,
  client,
}: {
  store: AppStore;
  client: EngineClient;
}) {
  const state = useSyncExternalStore(store.subscribe, store.getSnapshot);
  const {
    mode,
    storeArmed,
    setStoreArmed,
    shortcutMode,
    updateArmed,
    setUpdateArmed,
    walkActive,
    setWalkActive,
    midi,
  } = useConsole();
  // O version do MidiManager re-renderiza o banner de Learn (issue 13).
  const midiVersion = useSyncExternalStore(
    midi?.subscribe ?? noopSubscribe,
    () => midi?.version ?? 0,
  );
  void midiVersion;
  const blind = state.blind;
  const [bankHeight, setBankHeight] = useState(() => storedBankHeight(mode));
  const [matrixEditor, setMatrixEditor] = useState<number | null>(null);
  const [efxEditor, setEfxEditor] = useState<number | null>(null);
  const [buskTiming, setBuskTiming] = useState<BuskTiming>("beat");
  const [buskManualMs, setBuskManualMs] = useState(500);
  const buskMs = buskFadeMs(buskTiming, state.bpm, buskManualMs);
  const [walkList, setWalkList] = useState<number[]>([]);
  const [walkIndex, setWalkIndex] = useState(0);
  const [stageOpen, setStageOpen] = useState(() => storedStageOpen(mode));
  const [stageSize, setStageSize] = useState<StageSize>(() => storedStageSize(mode));
  const [stagePos, setStagePos] = useState<StagePosition>(() => storedStagePos(mode));
  // Paleta que originou os valores da seleção (issue 03): a UI guarda a última
  // aplicada e limpa quando o programmer esvazia ou a seleção muda.
  const [activePalette, setActivePalette] = useState<number | null>(null);
  // Visão da grade (issue 07): página única ou faixas (3 páginas), por projeto.
  const [view, setView] = useState<ConsoleView>(() => loadView(state.projectPath));
  const rootRef = useRef<HTMLDivElement>(null);
  const walkFixture =
    state.fixtures.find((fixture) => fixture.id === walkList[walkIndex]) ?? null;
  const drag = useRef<{ y: number; start: number } | null>(null);
  // Snapshot do programmer antes do Walk (issue 05): sair devolve valores+seleção.
  const walkSnapshot = useRef<{
    selection: number[];
    values: ProgrammerValue[];
  } | null>(null);

  // Trocar de projeto recarrega a visão da grade (issue 07).
  useEffect(() => setView(loadView(state.projectPath)), [state.projectPath]);

  const updateView = (next: ConsoleView) => {
    setView(next);
    saveView(state.projectPath, next);
  };

  // Cada modo lembra a própria altura e o próprio palco (o EDIT começa menor).
  useEffect(() => {
    setBankHeight(storedBankHeight(mode));
    setStageOpen(storedStageOpen(mode));
    setStageSize(storedStageSize(mode));
    setStagePos(storedStagePos(mode));
  }, [mode]);

  // `fade_in` das cenas da grade (o `scene.state` fica cacheado no store).
  // Só quando a lista de funções muda: depender de `sceneStates` aqui faria
  // cada resposta re-disparar as queries ainda pendentes (herd O(n²)).
  useEffect(() => {
    for (const fn of state.functions) {
      if (fn.kind === "Scene" && !state.sceneStates[fn.id]) {
        client.send({ cmd: "query.scene", id: fn.id });
      }
    }
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [state.functions, client]);

  // Walk (E5): guarda seleção + valores staged antes de acender um por vez e,
  // ao sair, reaplica o snapshot em vez de limpar o trabalho do operador
  // (issue 05).
  useEffect(() => {
    if (!walkActive) return;
    walkSnapshot.current = {
      selection: state.programmer.selection,
      values: state.programmer.values,
    };
    setWalkList(state.programmer.selection);
    setWalkIndex(0);
    return () => {
      const snapshot = walkSnapshot.current;
      walkSnapshot.current = null;
      client.send({ cmd: "programmer.clear" });
      if (!snapshot) return;
      client.send({ cmd: "programmer.select", fixtures: snapshot.selection, toggle: false });
      for (const value of snapshot.values) {
        client.send({
          cmd: "programmer.set_value",
          fixture: value.fixture,
          channel: value.channel,
          value: value.value,
        });
      }
    };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [walkActive]);

  // Walk: acende o focado (dimmer 100%, branco) e apaga os demais. Pan/Tilt
  // fica como está: conferir o rig na mira atual é o objetivo (issue 05).
  useEffect(() => {
    if (!walkActive || walkList.length === 0) return;
    const index = Math.min(walkIndex, walkList.length - 1);
    const focused = walkList[index];
    const others = walkList.filter((id) => id !== focused);
    if (others.length > 0) {
      client.send({ cmd: "programmer.select", fixtures: others, toggle: false });
      client.send({ cmd: "programmer.set_dimmer", value: 0 });
    }
    client.send({ cmd: "programmer.select", fixtures: [focused], toggle: false });
    client.send({ cmd: "programmer.set_dimmer", value: 255 });
    client.send({ cmd: "programmer.set_color", red: 255, green: 255, blue: 255, white: 255 });
  }, [walkActive, walkIndex, walkList, client]);

  // Walk: ←/→ percorrem, Esc sai.
  useEffect(() => {
    if (!walkActive) return;
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key === "Escape") {
        setWalkActive(false);
        return;
      }
      if (event.key === "ArrowRight") {
        event.preventDefault();
        setWalkIndex((index) => Math.min(index + 1, Math.max(0, walkList.length - 1)));
      } else if (event.key === "ArrowLeft") {
        event.preventDefault();
        setWalkIndex((index) => Math.max(index - 1, 0));
      }
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [walkActive, walkList.length, setWalkActive]);

  // Uma assinatura por conexão (issue 06): os universos do palco quando o PiP
  // está aberto, `[0]` quando só o drawer do EDIT precisa do DMX OUT. O
  // `status` entra para reassinar no reconnect (a queda limpa a assinatura).
  const channelKey = stageOpen
    ? Array.from({ length: Math.max(1, state.universes) }, (_, index) => index).join(",")
    : mode === "edit"
      ? "0"
      : "";
  useEffect(() => {
    if (!channelKey) return;
    const channels = channelKey.split(",").map(Number);
    client.send({ cmd: "subscribe", channels, channels_hz: STREAM_HZ });
    return () => client.send({ cmd: "subscribe", channels: [], channels_hz: STREAM_HZ });
  }, [channelKey, state.status, client]);

  // MIDI (issue 13): o mapa é do projeto; vínculos para funções/paletas que
  // não existem no show são ignorados com aviso.
  useEffect(() => {
    if (!midi) return;
    midi.setProject(state.projectPath);
    if (!state.consoleLoaded) return;
    midi.reconcile(
      state.functions.map((fn) => fn.id),
      state.palettes.map((palette) => palette.id),
    );
  }, [midi, state.projectPath, state.consoleLoaded, state.functions, state.palettes]);

  // Abre/fecha o palco e grava a preferência do modo.
  const toggleStage = useCallback(() => {
    setStageOpen((open) => {
      const next = !open;
      localStorage.setItem(stageKey(mode, "open"), next ? "1" : "0");
      return next;
    });
  }, [mode]);

  const changeStageSize = (size: StageSize) => {
    setStageSize(size);
    localStorage.setItem(stageKey(mode, "size"), size);
  };

  const commitStagePos = (position: StagePosition) => {
    localStorage.setItem(stageKey(mode, "pos"), JSON.stringify(position));
  };

  // Tecla V abre/fecha o palco (fora de inputs/modais).
  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.metaKey || event.ctrlKey || event.altKey) return;
      if (event.key !== "v" && event.key !== "V") return;
      const target = event.target as HTMLElement | null;
      if (target && ["INPUT", "TEXTAREA", "SELECT"].includes(target.tagName)) return;
      if (rootRef.current?.querySelector("[data-modal]")) return;
      event.preventDefault();
      toggleStage();
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [toggleStage]);

  const clampBank = (value: number) => Math.max(BANK_MIN, Math.min(BANK_MAX, value));
  const commitBank = (value: number) => {
    const clamped = clampBank(value);
    setBankHeight(clamped);
    localStorage.setItem(bankKey(mode), String(clamped));
  };

  // Clique simples substitui a seleção pelo grupo (as páginas de atributos
  // passam a refletir só ele); Shift/Cmd/Ctrl somam o grupo à seleção.
  const toggleGroup = (id: number, additive: boolean) =>
    client.send({ cmd: "programmer.select", groups: [id], toggle: additive });
  // Grade do grupo: célula/linha/coluna seleciona fixtures (Shift soma/alterna).
  const selectFixtures = (fixtures: number[], additive: boolean) =>
    client.send({ cmd: "programmer.select", fixtures, toggle: additive });
  // E2: no LIVE (STORE desarmado, sem BLIND e sem Shift) a paleta aplica ao
  // vivo com o fade musical; no EDIT/STORE/BLIND/Shift carrega na edição.
  const applyPalette = (id: number, shift: boolean) => {
    setActivePalette(id);
    const live = mode === "live" && !storeArmed && !blind && !shift;
    if (live) {
      client.send({
        cmd: "palette.apply",
        palette_id: id,
        fixture_ids: state.programmer.selection,
        fade_ms: buskMs,
      });
    } else {
      client.send({ cmd: "programmer.apply_palette", id });
    }
  };
  // A paleta ativa some quando o programmer é limpo ou a seleção troca.
  const selectionKey = state.programmer.selection.join(",");
  useEffect(() => {
    setActivePalette(null);
  }, [selectionKey]);
  useEffect(() => {
    if (state.programmer.values.length === 0) setActivePalette(null);
  }, [state.programmer.values.length]);

  const selected = state.programmer.selection.length;
  const addGroup = (name: string, fixtures: number[]) =>
    client.send({ cmd: "group.create", name, fixtures });
  // Bancada "alterada" (quadro 02, issue 33): grupo com alguma fixture staged.
  const staged = new Set(state.programmer.values.map((value) => value.fixture));
  const alteredGroups = new Set(
    state.groups
      .filter((group) => group.fixtures.some((id) => staged.has(id)))
      .map((group) => group.id),
  );

  // MIDI Learn (issue 13): alvo + contagem; expirou/outro show viram aviso.
  const learning = midi?.learning ?? null;
  const learnExpired = midi?.learnExpired ?? null;
  const midiNotice = midi !== null && (midi.foreignMap || midi.reconcileRemoved > 0);
  const midiUnavailable = midi !== null && midi.ready && !midi.available;
  const [, setMidiClock] = useState(0);
  useEffect(() => {
    if (!learning) return;
    const timer = setInterval(() => setMidiClock((tick) => tick + 1), 250);
    return () => clearInterval(timer);
  }, [learning]);
  const midiSeconds = Math.max(0, Math.ceil((midi?.learnRemainingMs ?? 0) / 1000));

  return (
    <div ref={rootRef} className="flex h-full min-h-0">
      <Pools
        groups={state.groups}
        fixtures={state.fixtures}
        selection={state.programmer.selection}
        onToggleGroup={toggleGroup}
        onAddGroup={addGroup}
        onRenameGroup={(id, name) => client.send({ cmd: "group.rename", id, name })}
        onDeleteGroup={(id) => client.send({ cmd: "group.delete", id })}
        onSetGroupFixtures={(id, fixtures) =>
          client.send({ cmd: "group.set_fixtures", id, fixtures })
        }
        onSetGroupLayout={(id, size, heads) =>
          client.send({ cmd: "group.set_layout", id, size, heads })
        }
        onSelectFixtures={selectFixtures}
        palettes={state.palettes}
        activePalette={activePalette}
        onApplyPalette={applyPalette}
        onCreatePalette={(palette_type, name, value) =>
          client.send({ cmd: "palette.create", palette_type, name, value })
        }
        onCapturePalette={(group, name) => client.send({ cmd: "palette.capture", group, name })}
        onRenamePalette={(id, name) => client.send({ cmd: "palette.rename", id, name })}
        onSetPaletteValue={(id, value) => client.send({ cmd: "palette.set_value", id, value })}
        onDeletePalette={(id) => client.send({ cmd: "palette.delete", id })}
      />
      <section
        className={`flex min-w-0 flex-1 flex-col border ${
          blind ? "border-danger" : mode === "edit" ? "border-edit" : "border-transparent"
        }`}
      >
        {walkActive && walkFixture && (
          <WalkBar
            fixture={walkFixture}
            index={walkIndex}
            total={walkList.length}
            onPrev={() => setWalkIndex((index) => Math.max(index - 1, 0))}
            onNext={() =>
              setWalkIndex((index) => Math.min(index + 1, walkList.length - 1))
            }
            onInvert={(axis) => {
              const [pan, tilt, swap] = walkFixture.invert ?? [false, false, false];
              client.send({
                cmd: "fixture.set_invert",
                id: walkFixture.id,
                pan: axis === "pan" ? !pan : pan,
                tilt: axis === "tilt" ? !tilt : tilt,
                swap: axis === "swap" ? !swap : swap,
              });
            }}
            onExit={() => setWalkActive(false)}
          />
        )}
        <BuskBar
          timing={buskTiming}
          onTiming={setBuskTiming}
          manualMs={buskManualMs}
          onManualMs={setBuskManualMs}
          fadeMs={buskMs}
          bpm={state.bpm}
          live={mode === "live" && !storeArmed && !blind}
          stageOpen={stageOpen}
          onToggleStage={toggleStage}
        />
        {state.locate.length > 0 && (
          <div
            role="status"
            aria-label="Locate ativo"
            className="flex shrink-0 items-center gap-2 border-b border-edit bg-edit/10 px-4 py-1.5"
          >
            <span className="text-[9px] font-medium tracking-[0.08em] text-edit uppercase">
              LOCATE ATIVO · {state.locate.length}
            </span>
            <button
              type="button"
              onClick={() =>
                client.send({ cmd: "fixture.locate", fixtures: state.locate, on: false })
              }
              className="h-6 cursor-pointer rounded border border-edit/60 px-2 text-[9px] font-medium tracking-[0.06em] text-edit uppercase hover:bg-edit/10"
            >
              Soltar locate
            </button>
          </div>
        )}
        {midi && (learning || learnExpired || midiNotice) && (
          <div
            role="status"
            aria-label="MIDI Learn"
            className="flex shrink-0 items-center gap-2 border-b border-accent bg-accent/10 px-4 py-1.5"
          >
            {learning ? (
              <>
                <span className="text-[9px] font-medium tracking-[0.08em] text-accent uppercase">
                  MIDI Learn: {midiTargetLabel(learning, state)} — mova um controle (
                  {midiSeconds} s)
                </span>
                <button
                  type="button"
                  onClick={() => midi.cancelLearn()}
                  className="h-6 cursor-pointer rounded border border-line px-2 text-[9px] tracking-[0.06em] text-ink-label uppercase hover:border-hover"
                >
                  Cancelar
                </button>
              </>
            ) : (
              <>
                <span
                  className={`text-[9px] font-medium tracking-[0.08em] uppercase ${
                    learnExpired ? "text-danger" : "text-edit"
                  }`}
                >
                  {learnExpired
                    ? `MIDI Learn expirou: ${midiTargetLabel(learnExpired, state)} — tente de novo`
                    : midi?.foreignMap
                      ? "Mapa de MIDI de outro show neste controlador — faça o Learn de novo"
                      : `${midi?.reconcileRemoved ?? 0} vínculo(s) de MIDI ignorados — a função/paleta não existe neste show`}
                </span>
                <button
                  type="button"
                  onClick={() => midi.dismissNotice()}
                  className="h-6 cursor-pointer rounded border border-line px-2 text-[9px] tracking-[0.06em] text-ink-label uppercase hover:border-hover"
                >
                  Fechar
                </button>
              </>
            )}
          </div>
        )}
        {mode === "live" && storeArmed && (
          <div
            role="status"
            aria-label="STORE armado"
            className="flex shrink-0 items-center gap-2 border-b border-select bg-select/10 px-4 py-1.5"
          >
            <span className="text-[10px] tracking-[0.06em] text-select uppercase">
              STORE armado — clique numa célula/fader para gravar · Esc cancela
            </span>
            <button
              type="button"
              onClick={() => setStoreArmed(false)}
              className="ml-auto h-6 cursor-pointer rounded border border-line px-2 text-[9px] font-medium tracking-[0.08em] text-ink-label uppercase hover:border-hover"
            >
              Cancelar
            </button>
          </div>
        )}
        {updateArmed && (
          <UpdateBanner
            name={
              state.functions.find(
                (fn) =>
                  fn.id ===
                  (state.programmer.activeEditTarget ?? state.programmer.origin),
              )?.name ?? "cena ativa"
            }
            onConfirm={() => {
              client.send({ cmd: "programmer.update_active", merge: true });
              setUpdateArmed(false);
            }}
            onCancel={() => setUpdateArmed(false)}
          />
        )}
        <div className="relative min-h-0 flex-1">
          <div className="h-full overflow-y-auto">
            <PlaybackGrid
              functions={state.functions}
              pages={state.consolePages}
              faders={state.consoleFaders}
              running={state.running}
              sceneStates={state.sceneStates}
              storeArmed={storeArmed}
              hasProgrammer={state.programmer.values.length > 0}
              programmerValues={state.programmer.values}
              palettes={state.palettes}
              view={view}
              onView={updateView}
              onStored={() => setStoreArmed(false)}
              client={client}
              onEditMatrix={setMatrixEditor}
              onEditEfx={setEfxEditor}
            />
          </div>
          {stageOpen && (
            <StagePanel
              fixtures={state.fixtures}
              universeValues={state.universeValues}
              selection={state.programmer.selection}
              onSelect={(ids) =>
                client.send({ cmd: "programmer.select", fixtures: ids, toggle: false })
              }
              blind={blind}
              size={stageSize}
              position={stagePos}
              onSize={changeStageSize}
              onPosition={setStagePos}
              onPositionCommit={commitStagePos}
              onClose={toggleStage}
            />
          )}
        </div>
        <div
          role="separator"
          aria-orientation="horizontal"
          aria-label="Redimensionar bancada"
          aria-valuenow={bankHeight}
          aria-valuemin={BANK_MIN}
          aria-valuemax={BANK_MAX}
          tabIndex={0}
          title="Arraste (ou use as setas) para redimensionar a bancada"
          onPointerDown={(event) => {
            event.preventDefault();
            // Captura para o arraste continuar fora da alça (jsdom não implementa).
            try {
              event.currentTarget.setPointerCapture(event.pointerId);
            } catch {
              /* sem captura: o arraste ainda funciona dentro da alça */
            }
            drag.current = { y: event.clientY, start: bankHeight };
          }}
          onPointerMove={(event) => {
            if (!drag.current) return;
            setBankHeight(
              clampBank(drag.current.start + (drag.current.y - event.clientY)),
            );
          }}
          onPointerUp={() => {
            if (!drag.current) return;
            drag.current = null;
            localStorage.setItem(bankKey(mode), String(bankHeight));
          }}
          onPointerCancel={() => {
            drag.current = null;
          }}
          onKeyDown={(event) => {
            if (event.key !== "ArrowUp" && event.key !== "ArrowDown") return;
            event.preventDefault();
            commitBank(bankHeight + (event.key === "ArrowUp" ? 16 : -16));
          }}
          className="h-1.5 shrink-0 cursor-row-resize bg-transparent hover:bg-edit/40 focus-visible:bg-edit/40"
        />
        <Bank
          groups={state.groups}
          altered={alteredGroups}
          faders={state.consoleFaders}
          functions={state.functions}
          client={client}
          height={bankHeight}
          storeArmed={storeArmed}
          hasProgrammer={state.programmer.values.length > 0}
          onStored={() => setStoreArmed(false)}
        />
        {mode === "edit" ? (
          <ProgrammerDrawer store={store} client={client} />
        ) : (
          <StatusBar
            message={
              blind
                ? "BLIND ATIVO · NADA VAI PARA A SAÍDA DMX"
                : shortcutMode === "configure"
                  ? "CONFIGURANDO TECLAS · CLIQUE NA CENA E PRESSIONE A TECLA"
                  : shortcutMode === "play"
                    ? "ATALHOS ATIVOS · DIGITAÇÃO BLOQUEADA"
                    : selected > 0
                      ? "APARELHOS SELECIONADOS"
                      : "NENHUM APARELHO SELECIONADO"
            }
            count={
              blind
                ? "SAÍDA CONGELADA"
                : shortcutMode !== null
                  ? "TECLAS"
                  : `${selected} ${selected === 1 ? "SELECIONADO" : "SELECIONADOS"}`
            }
            tone={blind ? "blind" : "normal"}
            midi={midiUnavailable ? "MIDI INDISPONÍVEL · SEM WEBMIDI NESTE APP" : undefined}
          />
        )}
      </section>
      {efxEditor !== null && (
        <EfxEditor
          id={efxEditor}
          store={store}
          client={client}
          onClose={() => setEfxEditor(null)}
        />
      )}
      {matrixEditor !== null && (
        <MatrixEditor
          id={matrixEditor}
          store={store}
          client={client}
          onClose={() => setMatrixEditor(null)}
        />
      )}
    </div>
  );
}

/// Nome legível do alvo do MIDI Learn para o banner (issue 13).
function midiTargetLabel(target: MidiTarget, state: AppState): string {
  switch (target.kind) {
    case "fader":
      return `Fader ${target.slot + 1}`;
    case "flash":
      return `Flash ${target.slot + 1}`;
    case "palette":
      return `Paleta ${state.palettes.find((palette) => palette.id === target.id)?.name ?? target.id}`;
    case "function":
      return `Função ${state.functions.find((fn) => fn.id === target.id)?.name ?? target.id}`;
    case "tap":
      return "Tap tempo";
  }
}

/// Popover compacto do Walk (E5): aparelho focado, navegação e correções de
/// Pan/Tilt em um clique.
function WalkBar({
  fixture,
  index,
  total,
  onPrev,
  onNext,
  onInvert,
  onExit,
}: {
  fixture: FixtureInfo;
  index: number;
  total: number;
  onPrev: () => void;
  onNext: () => void;
  onInvert: (axis: "pan" | "tilt" | "swap") => void;
  onExit: () => void;
}) {
  const [pan, tilt, swap] = fixture.invert ?? [false, false, false];
  return (
    <div
      role="status"
      aria-label="Walk"
      className="flex shrink-0 items-center gap-2 border-b border-edit bg-edit/10 px-4 py-1.5"
    >
      <span className="text-[9px] tracking-[0.1em] text-edit uppercase">Walk</span>
      <button
        type="button"
        onClick={onPrev}
        disabled={index === 0}
        aria-label="Aparelho anterior"
        className="h-6 w-6 cursor-pointer rounded border border-line text-[10px] text-ink-label disabled:opacity-40"
      >
        ‹
      </button>
      <span className="font-mono text-[10px] text-ink">
        {index + 1}/{total}
      </span>
      <button
        type="button"
        onClick={onNext}
        disabled={index >= total - 1}
        aria-label="Próximo aparelho"
        className="h-6 w-6 cursor-pointer rounded border border-line text-[10px] text-ink-label disabled:opacity-40"
      >
        ›
      </button>
      <span className="min-w-0 truncate text-[10px] tracking-[0.06em] text-ink uppercase">
        {fixture.name} · Univ {fixture.universe + 1} · Addr {String(fixture.address + 1).padStart(3, "0")}
      </span>
      <span className="flex-1" />
      <button
        type="button"
        aria-pressed={pan}
        onClick={() => onInvert("pan")}
        className={`h-6 cursor-pointer rounded border px-2 text-[9px] font-medium tracking-[0.06em] uppercase ${
          pan ? "border-edit bg-edit/20 text-edit" : "border-line text-ink-label"
        }`}
      >
        Invert Pan
      </button>
      <button
        type="button"
        aria-pressed={tilt}
        onClick={() => onInvert("tilt")}
        className={`h-6 cursor-pointer rounded border px-2 text-[9px] font-medium tracking-[0.06em] uppercase ${
          tilt ? "border-edit bg-edit/20 text-edit" : "border-line text-ink-label"
        }`}
      >
        Invert Tilt
      </button>
      <button
        type="button"
        aria-pressed={swap}
        onClick={() => onInvert("swap")}
        className={`h-6 cursor-pointer rounded border px-2 text-[9px] font-medium tracking-[0.06em] uppercase ${
          swap ? "border-edit bg-edit/20 text-edit" : "border-line text-ink-label"
        }`}
      >
        Swap P/T
      </button>
      <button
        type="button"
        onClick={onExit}
        className="h-6 cursor-pointer rounded border border-line px-2 text-[9px] font-medium tracking-[0.06em] text-ink-label uppercase hover:border-hover"
      >
        Sair
      </button>
    </div>
  );
}

/// Barra compacta de busk (E2): presets de tempo musical + modo Manual. Fica
/// no topo da área de trabalho, sem criar painel novo. No fim mora o gatilho do
/// palco (issue 01) — a barra própria do Stage saiu.
function BuskBar({
  timing,
  onTiming,
  manualMs,
  onManualMs,
  fadeMs,
  bpm,
  live,
  stageOpen,
  onToggleStage,
}: {
  timing: BuskTiming;
  onTiming: (timing: BuskTiming) => void;
  manualMs: number;
  onManualMs: (ms: number) => void;
  fadeMs: number;
  bpm: number;
  live: boolean;
  stageOpen: boolean;
  onToggleStage: () => void;
}) {
  return (
    <div
      aria-label="Busk de paletas"
      className="flex shrink-0 items-center gap-2 border-b border-line bg-surface px-4 py-1.5"
    >
      <span className="text-[9px] tracking-[0.1em] text-dim uppercase">Busk</span>
      <div className="flex items-center gap-[3px] rounded-md border border-line bg-field p-[2px]">
        {BUSK_TIMINGS.map((entry) => (
          <button
            key={entry.value}
            type="button"
            aria-pressed={timing === entry.value}
            onClick={() => onTiming(entry.value)}
            className={`h-[22px] cursor-pointer rounded px-2 text-[9px] font-medium tracking-[0.06em] uppercase ${
              timing === entry.value ? "bg-track text-ink" : "text-dim hover:text-muted"
            }`}
          >
            {entry.label}
          </button>
        ))}
      </div>
      {timing === "manual" && (
        <input
          type="number"
          min={0}
          step={50}
          value={manualMs}
          aria-label="Fade manual (ms)"
          onChange={(event) => onManualMs(Number(event.target.value) || 0)}
          className="h-[22px] w-[70px] rounded border border-line bg-control px-1.5 font-mono text-[10px] text-ink"
        />
      )}
      <span className="font-mono text-[10px] text-accent">{fadeMs} ms</span>
      <span className="text-[9px] text-dim">
        {live ? "LIVE · clique aplica com fade" : "EDIT · clique carrega no programmer"}
        {bpm > 0 ? ` · ${bpm} BPM` : " · BPM 0 (120)"}
      </span>
      <span className="flex-1" />
      <button
        type="button"
        onClick={onToggleStage}
        aria-pressed={stageOpen}
        aria-expanded={stageOpen}
        title="Palco 2D (tecla V)"
        className={`h-[22px] cursor-pointer rounded border px-2 text-[9px] font-medium tracking-[0.08em] uppercase ${
          stageOpen
            ? "border-edit bg-edit/20 text-edit"
            : "border-line bg-control text-ink-label hover:border-hover"
        }`}
      >
        {stageOpen ? "▾ PALCO" : "▸ PALCO"}
      </button>
    </div>
  );
}

/// Banner do UPDATE rápido (E1): a tecla U arma o alvo; Enter confirma e Esc
/// cancela. Fica no topo da área de trabalho, sem criar painel novo.
function UpdateBanner({
  name,
  onConfirm,
  onCancel,
}: {
  name: string;
  onConfirm: () => void;
  onCancel: () => void;
}) {
  return (
    <div
      role="status"
      aria-label="Confirmar update"
      className="flex shrink-0 items-center gap-2 border-b border-edit bg-edit/10 px-4 py-1.5"
    >
      <span className="text-[10px] tracking-[0.06em] text-edit uppercase">
        Update: {name} — Enter p/ confirmar, Esc p/ cancelar
      </span>
      <button
        type="button"
        onClick={onConfirm}
        className="h-6 cursor-pointer rounded bg-edit px-2 text-[9px] font-medium tracking-[0.08em] text-app uppercase"
      >
        Confirmar
      </button>
      <button
        type="button"
        onClick={onCancel}
        className="h-6 cursor-pointer rounded border border-line px-2 text-[9px] font-medium tracking-[0.08em] text-ink-label uppercase hover:border-hover"
      >
        Cancelar
      </button>
    </div>
  );
}
