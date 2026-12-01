//! Hotkeys globais do console (E1): mão esquerda fixa no teclado.
//!
//! 1–9 seleciona os primeiros grupos (Shift soma), L = Locate, C = Clear
//! progressivo, S = arma STORE, U = UPDATE rápido (Enter confirma/Esc cancela),
//! B = Blind e Espaço = Tap Tempo (ou GO numa cue list focada).
//!
//! Ignora quando o foco está em `<input>`/`<textarea>`/`<select>`/editável, com
//! modal aberto ou no modo de configuração de teclas. No modo "Atalhos" as
//! teclas do mapa do usuário vencem (o handler do `Shell` cuida delas).

import { useEffect, useRef, type RefObject } from "react";
import type { EngineClient } from "../protocol";
import { AppStore } from "../store";
import { tapBpm } from "../lib/tap";
import type { ConsoleMode, ShortcutMode } from "./ConsoleContext";

const CLEAR_DOUBLE_MS = 500;

function isTypingTarget(target: EventTarget | null): boolean {
  const element = target as HTMLElement | null;
  if (!element) return false;
  const tag = element.tagName;
  if (tag === "INPUT" || tag === "TEXTAREA" || tag === "SELECT") return true;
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
          client.send({
            cmd: "console.fader_flash",
            slot: Number(flash[1]) - 1,
            active: true,
          });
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
          // Prioridade: cue list focada → GO; botão focado → deixa o botão
          // ativar (acessibilidade); senão Tap Tempo.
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
          if (active && (active.tagName === "BUTTON" || active.tagName === "A")) return;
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
      client.send({
        cmd: "console.fader_flash",
        slot: Number(flash[1]) - 1,
        active: false,
      });
    };
    window.addEventListener("keydown", onKeyDown, true);
    window.addEventListener("keyup", onKeyUp, true);
    return () => {
      window.removeEventListener("keydown", onKeyDown, true);
      window.removeEventListener("keyup", onKeyUp, true);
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
