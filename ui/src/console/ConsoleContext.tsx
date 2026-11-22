//! Estado de UI do console: modo LIVE/EDIT e STORE armado. Blind e programmer
//! vêm do engine (`state.blind`, `state.programmer`).

import { createContext, useContext } from "react";

export type ConsoleMode = "live" | "edit";

export interface ConsoleUi {
  mode: ConsoleMode;
  setMode: (mode: ConsoleMode) => void;
  storeArmed: boolean;
  setStoreArmed: (armed: boolean) => void;
}

export const ConsoleContext = createContext<ConsoleUi | null>(null);

export function useConsole(): ConsoleUi {
  const value = useContext(ConsoleContext);
  if (!value) {
    throw new Error("useConsole fora do Shell");
  }
  return value;
}