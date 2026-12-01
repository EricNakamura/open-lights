//! Estado de UI do console: modo LIVE/EDIT e STORE armado. Blind e programmer
//! vêm do engine (`state.blind`, `state.programmer`).

import { createContext, useContext } from "react";
import type { MidiManager } from "./midi/MidiManager";

export type ConsoleMode = "live" | "edit";

/// Modo dos atalhos de teclado: desligado, configurando (clique na cena e tecla)
/// ou tocando (as teclas disparam; digitação/edição por teclado é bloqueada).
export type ShortcutMode = "configure" | "play" | null;

export interface ConsoleUi {
  mode: ConsoleMode;
  setMode: (mode: ConsoleMode) => void;
  storeArmed: boolean;
  setStoreArmed: (armed: boolean) => void;
  /// UPDATE rápido armado (tecla U): Enter confirma, Esc cancela (E1).
  updateArmed: boolean;
  setUpdateArmed: (armed: boolean) => void;
  /// Walk/Highlight (E5): percorre a seleção acendendo um aparelho por vez.
  walkActive: boolean;
  setWalkActive: (active: boolean) => void;
  shortcutMode: ShortcutMode;
  setShortcutMode: (mode: ShortcutMode) => void;
  /// Função escolhida na configuração à espera da tecla.
  assignTarget: number | null;
  setAssignTarget: (id: number | null) => void;
  /// tecla normalizada → id da função.
  shortcuts: Record<string, number>;
  /// WebMIDI Learn (E4); `null` até o `Shell` inicializar.
  midi: MidiManager | null;
}

export const ConsoleContext = createContext<ConsoleUi | null>(null);

export function useConsole(): ConsoleUi {
  const value = useContext(ConsoleContext);
  if (!value) {
    throw new Error("useConsole fora do Shell");
  }
  return value;
}