//! Estado de abertura do menu: ponto do clique + payload, com `open`/`close`.
//! O `open` já faz `preventDefault` do `contextmenu` — use direto no handler.

import { useCallback, useState } from "react";
import type { MouseEvent as ReactMouseEvent } from "react";

export interface MenuPoint {
  x: number;
  y: number;
}

export interface MenuState<P> {
  point: MenuPoint;
  payload: P;
}

/// Payload obrigatório só quando o tipo tem payload: `useContextMenu<Friagem>()`
/// exige `open(evento, friagem)`; `useContextMenu()` chama `open(evento)`.
type OpenArgs<P> = undefined extends P ? [payload?: P] : [payload: P];

/// `[estado, abrir, fechar]`, no formato de um `useState`.
export function useContextMenu<P = undefined>() {
  const [state, setState] = useState<MenuState<P> | null>(null);
  const open = useCallback((event: ReactMouseEvent, ...args: OpenArgs<P>) => {
    event.preventDefault();
    setState({ point: { x: event.clientX, y: event.clientY }, payload: args[0] as P });
  }, []);
  const close = useCallback(() => setState(null), []);
  return [state, open, close] as const;
}
