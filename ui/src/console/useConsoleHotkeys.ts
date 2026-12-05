//! Hotkeys globais do console (E1): mão esquerda fixa no teclado.
//!
//! 1–9 seleciona os primeiros grupos (Shift soma), L = Locate, C = Clear
//! progressivo, S = arma STORE, U = UPDATE rápido (Enter confirma/Esc cancela),
//! B = Blind e Espaço = Tap Tempo (ou GO numa cue list focada).
//!
//! Ignora quando o foco está num campo de texto de verdade
//! (`<textarea>`, `<select>`, editável e `<input>` de texto/número), com modal
//! aberto ou no modo de configuração de teclas. Faders/checkboxes são
//! controles do console: as teclas continuam valendo com eles focados. No modo
//! "Atalhos" as teclas do mapa do usuário vencem (o handler do `Shell` cuida
//! delas).

import { useEffect, useRef, type RefObject } from "react";
import type { EngineClient } from "../protocol";
import { AppStore } from "../store";
import { tapBpm } from "../lib/tap";
import type { ConsoleMode, ShortcutMode } from "./ConsoleContext";

const CLEAR_DOUBLE_MS = 500;
const TEXT_INPUT_TYPES = new Set([
  "text",
  "search",
  "number",
  "password",
  "email",
  "url",
  "tel",
]);

function isTypingTarget(target: EventTarget | null): boolean {
  const element = target as HTMLElement | null;
  if (!element) return false;
  const tag = element.tagName;
  if (tag === "TEXTAREA" || tag === "SELECT") return true;
  if (tag === "INPUT") return TEXT_INPUT_TYPES.has((element as HTMLInputElement).type);
  return element.isContentEditable;
}

/// Teclas que o hook trata (usado pelo `Shell` para não engolir no modo Atalhos).
export function isConsoleVerbKey(event: KeyboardEvent): boolean {
  if (event.metaKey || event.ctrlKey || event.altKey) return false;
  if (/^Digit[1-9]$/.test(event.code) || /^[1-9]$/.test(event.key)) return true;
  return ["l", "L", "c", "C", "s", "S", "u", "U", "b", "B", " "].includes(event.key);
}

/// Dígito 1–9 pelo `code` (Shift+1 vira `!` no `key`, mas o `code` segue
/// `Digit1`).
function digitKey(event: KeyboardEvent): number | null {
  const fromCode = /^Digit([1-9])$/.exec(event.code)?.[1];
  const digit = fromCode ?? (/^[1-9]$/.test(event.key) ? event.key : null);
  return digit === null ? null : Number(digit);
}

export function useConsoleHotkeys({
  store,
  client,
  enabled,
  mode,
  storeArmed,
  setStoreArmed,
  updateArmed,
  setUpdateArmed,
  shortcutMode,
  shortcuts,
  rootRef,
}: {
  store: AppStore;
  client: EngineClient;
  enabled: boolean;
  mode: ConsoleMode;
  storeArmed: boolean;
  setStoreArmed: (armed: boolean) => void;
  updateArmed: boolean;
  setUpdateArmed: (armed: boolean) => void;
  shortcutMode: ShortcutMode;
  shortcuts: Record<string, number>;
  /// Raiz do console: só um modal **desta** tela bloqueia as teclas.
  rootRef?: RefObject<HTMLElement | null>;
}) {
  const taps = useRef<number[]>([]);
  const lastClear = useRef(0);
  // Slots com F1–F8 pressionado; blur/Alt-Tab pode perder o keyup (issue 02).
  const activeFlashes = useRef(new Set<number>());

  useEffect(() => {
    if (!enabled) return;
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.metaKey || event.ctrlKey || event.altKey) return;
      if (isTypingTarget(event.target)) return;
      // F1–F8: Flash momentâneo dos faders 1–8 (E3).
      const flash = /^F([1-8])$/.exec(event.key);
      if (flash) {
        event.preventDefault();
        event.stopPropagation();
        if (!event.repeat) {
          const slot = Number(flash[1]) - 1;
          activeFlashes.current.add(slot);
          client.send({ cmd: "console.fader_flash", slot, active: true });
        }
        return;
      }
      const modalOpen = rootRef?.current
        ? rootRef.current.querySelector("[data-modal]") !== null
        : document.querySelector("[data-modal]") !== null;
      if (modalOpen) return;
      if (shortcutMode === "configure") return;

      const state = store.getSnapshot();
      const key = event.key;

      // STORE armado (issue 11): Esc sempre desarma antes de qualquer verbo.
      if (storeArmed && key === "Escape") {
        event.preventDefault();
        event.stopPropagation();
        setStoreArmed(false);
        return;
      }

      // UPDATE armado: Enter confirma, Esc cancela; o resto não dispara verbos.
      if (updateArmed) {
        if (key === "Enter") {
          event.preventDefault();
          event.stopPropagation();
          client.send({ cmd: "programmer.update_active", merge: true });
          setUpdateArmed(false);
        } else if (key === "Escape") {
          event.preventDefault();
          event.stopPropagation();
          setUpdateArmed(false);
        }
        return;
      }

      // No modo Atalhos, as teclas do mapa do usuário pertencem ao Shell.
      if (shortcutMode === "play" && shortcuts[key] !== undefined) return;

      const handle = () => {
        event.preventDefault();
        event.stopPropagation();
      };

      const digit = digitKey(event);
      if (digit !== null) {
        const group = state.groups[digit - 1];
        if (!group) return;
        handle();
        client.send({
          cmd: "programmer.select",
          groups: [group.id],
          toggle: event.shiftKey,
        });
        return;
      }

      switch (key) {
        case "l":
        case "L": {
          const selection = state.programmer.selection;
          if (selection.length === 0) return;
          handle();
          const located = new Set(state.locate);
          const allOn = selection.every((id) => located.has(id));
          client.send({ cmd: "fixture.locate", fixtures: selection, on: !allOn });
          return;
        }
        case "c":
        case "C": {
          handle();
          const now = performance.now();
          const double = event.shiftKey || now - lastClear.current < CLEAR_DOUBLE_MS;
          lastClear.current = now;
          client.send({ cmd: "programmer.clear" });
          if (double) client.send({ cmd: "programmer.clear_selection" });
          return;
        }
        case "s":
        case "S":
          handle();
          setStoreArmed(!storeArmed);
          return;
        case "u":
        case "U": {
          const target = state.programmer.activeEditTarget ?? state.programmer.origin;
          if (state.programmer.values.length === 0 || target === null) return;
          handle();
          setUpdateArmed(true);
          return;
        }
        case "b":
        case "B":
          handle();
          if (mode === "edit") {
            client.send({ cmd: "programmer.blind", on: !state.programmer.blind });
          } else {
            client.send({ cmd: "engine.blind", on: !state.blind });
          }
          return;
        case " ": {
          // Prioridade: cue list focada → GO. Fora de modal, Espaço é Tap
          // Tempo mesmo com um controle do console focado (issue 01): o clique
          // do botão focado não pode desligar a cena/acionar o último controle.
          const active = document.activeElement as HTMLElement | null;
          const cueId =
            active?.dataset.kind === "Chaser" ? Number(active.dataset.functionId) : NaN;
          if (Number.isFinite(cueId)) {
            handle();
            client.send({
              cmd: "function.set_status",
              id: cueId,
              status: state.running.has(cueId) ? "stopped" : "running",
            });
            return;
          }
          if (
            active &&
            (active.tagName === "BUTTON" || active.tagName === "A") &&
            active.closest("[data-modal]")
          ) {
            return;
          }
          handle();
          const result = tapBpm(taps.current, performance.now());
          taps.current = result.taps;
          if (result.bpm > 0) client.send({ cmd: "engine.set_bpm", bpm: result.bpm });
          return;
        }
      }
    };
    const onKeyUp = (event: KeyboardEvent) => {
      const flash = /^F([1-8])$/.exec(event.key);
      if (!flash) return;
      event.preventDefault();
      const slot = Number(flash[1]) - 1;
      activeFlashes.current.delete(slot);
      client.send({ cmd: "console.fader_flash", slot, active: false });
    };
    // Release de emergência (issue 02): blur/Alt-Tab não entrega o keyup.
    const releaseFlashes = () => {
      for (const slot of activeFlashes.current) {
        client.send({ cmd: "console.fader_flash", slot, active: false });
      }
      activeFlashes.current.clear();
    };
    const onVisibility = () => {
      if (document.hidden) releaseFlashes();
    };
    window.addEventListener("keydown", onKeyDown, true);
    window.addEventListener("keyup", onKeyUp, true);
    window.addEventListener("blur", releaseFlashes);
    document.addEventListener("visibilitychange", onVisibility);
    return () => {
      releaseFlashes();
      window.removeEventListener("keydown", onKeyDown, true);
      window.removeEventListener("keyup", onKeyUp, true);
      window.removeEventListener("blur", releaseFlashes);
      document.removeEventListener("visibilitychange", onVisibility);
    };
  }, [
    enabled,
    mode,
    storeArmed,
    updateArmed,
    shortcutMode,
    shortcuts,
    client,
    store,
    setStoreArmed,
    setUpdateArmed,
    rootRef,
  ]);
}
