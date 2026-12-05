//! Shell do console: TopBar + área de trabalho + dock direito. O contexto de
//! UI (LIVE/EDIT, STORE armado, atalhos de teclado) mora aqui; blind/programmer
//! vêm do engine.
//!
//! Atalhos: **Teclas** liga o modo de configuração (clique numa cena e pressione
//! a tecla); **Atalhos** liga o modo de uso (as teclas disparam as cenas e a
//! digitação/edição por teclado é bloqueada). Os dois modos são exclusivos.

import { useEffect, useMemo, useRef, useState, useSyncExternalStore } from "react";
import type { EngineClient } from "../protocol";
import { AppStore } from "../store";
import { ConsoleContext, type ConsoleMode, type ShortcutMode } from "./ConsoleContext";
import { SideDock } from "./SideDock";
import { isConsoleVerbKey, useConsoleHotkeys } from "./useConsoleHotkeys";
import { MidiManager } from "./midi/MidiManager";
import { tapBpm } from "../lib/tap";
import {
  loadShortcuts,
  normalizeShortcutKey,
  saveShortcuts,
} from "./shortcuts";
import { TopBar } from "./TopBar";

const MODIFIER_KEYS = ["Shift", "Control", "Alt", "Meta", "CapsLock"];

export function Shell({
  store,
  client,
  onSetup,
  children,
}: {
  store: AppStore;
  client: EngineClient;
  onSetup: () => void;
  children: React.ReactNode;
}) {
  const state = useSyncExternalStore(store.subscribe, store.getSnapshot);
  const [mode, setMode] = useState<ConsoleMode>("live");
  const [storeArmed, setStoreArmed] = useState(false);
  const [updateArmed, setUpdateArmed] = useState(false);
  const [walkActive, setWalkActive] = useState(false);
  const project = state.projectPath;
  const [shortcuts, setShortcuts] = useState<Record<string, number>>(() =>
    loadShortcuts(project),
  );
  const [loadedFor, setLoadedFor] = useState<string | null>(null);
  const [shortcutMode, setShortcutModeState] = useState<ShortcutMode>(null);
  const [assignTarget, setAssignTarget] = useState<number | null>(null);
  const rootRef = useRef<HTMLDivElement>(null);
  const midiTaps = useRef<number[]>([]);
  const midi = useMemo(
    () =>
      new MidiManager(client, () => {
        const result = tapBpm(midiTaps.current, performance.now());
        midiTaps.current = result.taps;
        if (result.bpm > 0) client.send({ cmd: "engine.set_bpm", bpm: result.bpm });
      }),
    [client],
  );
  useEffect(() => {
    void midi.init();
  }, [midi]);

  // Trocar de projeto recarrega o mapa; o save só vale para o projeto carregado
  // (senão o mapa antigo seria gravado na chave nova antes do load).
  // Troca de projeto: parte do cache local até o `console.list` do arquivo
  // chegar (aí os atalhos do `.qxw` vencem).
  useEffect(() => {
    setLoadedFor(null);
    setShortcuts(loadShortcuts(project));
  }, [project]);
  useEffect(() => {
    if (!state.consoleLoaded || loadedFor === project) return;
    const fromProject = Object.fromEntries(
      state.consoleShortcuts.map((shortcut) => [shortcut.key, shortcut.function]),
    );
    const map =
      Object.keys(fromProject).length > 0 ? fromProject : loadShortcuts(project);
    setShortcuts(map);
    saveShortcuts(project, map);
    setLoadedFor(project);
  }, [state.consoleLoaded, state.consoleShortcuts, project, loadedFor]);
  useEffect(() => {
    if (loadedFor === project) saveShortcuts(project, shortcuts);
  }, [shortcuts, project, loadedFor]);

  /// Grava no `.qxw` (o host marca o projeto como alterado) e no cache local.
  const commitShortcuts = (next: Record<string, number>) => {
    setShortcuts(next);
    saveShortcuts(project, next);
    client.send({
      cmd: "console.set_shortcuts",
      shortcuts: Object.entries(next).map(([key, function_]) => ({
        key,
        function: function_,
      })),
    });
  };

  const setShortcutMode = (next: ShortcutMode) => {
    setShortcutModeState(next);
    if (next !== "configure") setAssignTarget(null);
    if (next === "play") {
      (document.activeElement as HTMLElement | null)?.blur();
    }
  };

  // Handler global: configuração captura a próxima tecla; uso dispara a cena e
  // bloqueia digitação/edição (inputs, Enter/Espaço, setas) para o show não
  // mudar por acidente. Modais ficam de fora (o usuário abriu de propósito).
  useEffect(() => {
    if (!shortcutMode) return;
    const onKeyDown = (event: KeyboardEvent) => {
      const modalOpen = document.querySelector("[data-modal]") !== null;
      if (shortcutMode === "configure") {
        if (modalOpen) return;
        if (event.key === "Escape") {
          setAssignTarget(null);
          return;
        }
        if (assignTarget === null || MODIFIER_KEYS.includes(event.key)) return;
        if (event.metaKey || event.ctrlKey || event.altKey) return;
        event.preventDefault();
        event.stopPropagation();
        const key = normalizeShortcutKey(event);
        commitShortcuts({ ...shortcuts, [key]: assignTarget });
        setAssignTarget(null);
        return;
      }
      // Modo Atalhos: Cmd/Ctrl seguem funcionando (salvar, devtools etc.).
      if (event.metaKey || event.ctrlKey || event.altKey) return;
      // Com um modal aberto, o teclado pertence ao modal (digitar/renomear).
      if (modalOpen) return;
      const key = normalizeShortcutKey(event);
      const target = shortcuts[key];
      if (
        target !== undefined &&
        store.getSnapshot().functions.some((fn) => fn.id === target)
      ) {
        event.preventDefault();
        event.stopPropagation();
        if (event.repeat) return;
        const running = store.getSnapshot().running;
        client.send({
          cmd: "function.set_status",
          id: target,
          status: running.has(target) ? "stopped" : "running",
        });
        return;
      }
      if (event.key === "Escape" || event.key === "Tab" || /^F\d{1,2}$/.test(event.key)) {
        return;
      }
      // Verbos do console (E1) pertencem ao `useConsoleHotkeys`.
      if (isConsoleVerbKey(event)) return;
      event.preventDefault();
      event.stopPropagation();
      const active = document.activeElement as HTMLElement | null;
      if (active && active !== document.body) active.blur();
    };
    window.addEventListener("keydown", onKeyDown, true);
    return () => window.removeEventListener("keydown", onKeyDown, true);
  }, [shortcutMode, assignTarget, shortcuts, client, store]);

  useConsoleHotkeys({
    store,
    client,
    enabled: true,
    mode,
    storeArmed,
    setStoreArmed,
    updateArmed,
    setUpdateArmed,
    shortcutMode,
    shortcuts,
    rootRef,
  });

  const ui = useMemo(
    () => ({
      mode,
      setMode,
      storeArmed,
      setStoreArmed,
      updateArmed,
      setUpdateArmed,
      walkActive,
      setWalkActive,
      shortcutMode,
      setShortcutMode,
      assignTarget,
      setAssignTarget,
      shortcuts,
      midi,
    }),
    [mode, storeArmed, updateArmed, walkActive, shortcutMode, assignTarget, shortcuts, midi],
  );
  return (
    <ConsoleContext.Provider value={ui}>
      <div ref={rootRef} data-console-control className="flex h-full flex-col bg-app font-ui text-ink">
        <TopBar state={state} client={client} onSetup={onSetup} />
        <div className="flex min-h-0 flex-1">
          <main className="min-h-0 min-w-0 flex-1">{children}</main>
          <SideDock
            client={client}
            blind={state.blind}
            blindProgrammer={state.programmer.blind}
            origin={state.programmer.origin}
            originName={
              state.functions.find((fn) => fn.id === state.programmer.origin)?.name
            }
            activeTarget={state.programmer.activeEditTarget}
            activeTargetName={
              state.functions.find((fn) => fn.id === state.programmer.activeEditTarget)?.name
            }
          />
        </div>
      </div>
    </ConsoleContext.Provider>
  );
}
