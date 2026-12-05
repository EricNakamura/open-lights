//! Modo da grade PLAYBACK (issue 07): **página única** (comportamento clássico)
//! ou **faixas** — 3 páginas, uma por linha, para ver dimmer/cor/efeito na
//! mesma tela sem trocar de página.
//!
//! A visão é preferência de UI por projeto (`localStorage`), como a altura da
//! bancada e o palco; o `.qxw` continua sendo a fonte das páginas/células.

import type { ConsolePageInfo } from "../../protocol";

export type ConsoleViewMode = "page" | "lanes";

export interface ConsoleView {
  mode: ConsoleViewMode;
  /// Página por linha no modo faixas (`null` = linha vazia). Vazio = automático
  /// (as 3 primeiras páginas), para o show recém-aberto já mostrar algo.
  rows: (number | null)[];
}

/// Linhas do modo faixas.
export const LANES = 3;

/// Células visíveis por faixa (uma linha da grade).
export const LANE_SLOTS = 11;

const PREFIX = "openlights.view";

function storageKey(project: string): string {
  return `${PREFIX}:${project || "default"}`;
}

export function loadView(project: string): ConsoleView {
  try {
    const raw = localStorage.getItem(storageKey(project));
    if (!raw) return { mode: "page", rows: [] };
    const parsed = JSON.parse(raw) as Partial<ConsoleView>;
    const rows = Array.isArray(parsed.rows)
      ? parsed.rows.slice(0, LANES).map((row) => (typeof row === "number" ? row : null))
      : [];
    return { mode: parsed.mode === "lanes" ? "lanes" : "page", rows };
  } catch {
    return { mode: "page", rows: [] };
  }
}

export function saveView(project: string, view: ConsoleView): void {
  try {
    localStorage.setItem(storageKey(project), JSON.stringify(view));
  } catch {
    /* localStorage cheio/indisponível: a visão vale só desta sessão */
  }
}

/// Páginas efetivas das faixas: as escolhidas ou, sem escolha, as 3 primeiras.
export function lanePages(
  view: ConsoleView,
  pages: ConsolePageInfo[],
): (number | null)[] {
  const rows =
    view.rows.length === LANES ? view.rows : pages.slice(0, LANES).map((page) => page.id);
  return Array.from({ length: LANES }, (_, index) => rows[index] ?? null);
}
