//! Estado de UI do console: modo LIVE/EDIT, blind e STORE armado. Nada disto
//! vive no engine ainda (E2b/E3); até lá é só apresentação (ver
//! `.scratch/console-redesign/map.md`).

import { createContext, useContext } from "react";

export type ConsoleMode = "live" | "edit";

export interface ConsoleUi {
  mode: ConsoleMode;
  setMode: (mode: ConsoleMode) => void;
  blind: boolean;
  setBlind: (on: boolean) => void;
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
