//! Slot → função de uma página do console. Compartilhado pela grade e pelo
//! modal de "Mover para página" (issues 16/17): os dois precisam enxergar os
//! mesmos slots visíveis, inclusive os que o fill da página 0 preenche.

import type { ConsolePageInfo, FunctionInfo } from "../../protocol";
import { SLOTS, TOTAL } from "./constants";

/// Slot → função da página. Sem página, é o sequencial de hoje. Com página, os
/// vinculados ficam no slot; `fill` (primeira página) deixa as funções **sem
/// vínculo em nenhuma página** preencherem as lacunas na ordem (issue 34:
/// páginas seguintes são explícitas). O fill considera os vínculos de todas as
/// páginas (issue 16): mover/desvincular na página 0 não devolve a função para
/// a grade.
export function consoleSlots(
  functions: FunctionInfo[],
  pages: ConsolePageInfo[],
  pageIndex: number,
): (FunctionInfo | undefined)[] {
  const page = pages[pageIndex];
  if (!page) {
    const count = Math.max(SLOTS, functions.length);
    return Array.from({ length: count }, (_, index) => functions[index]);
  }
  const byId = new Map(functions.map((fn) => [fn.id, fn]));
  const bound = new Map<number, FunctionInfo>();
  for (const cell of page.cells) {
    const fn = byId.get(cell.function);
    if (fn && cell.slot < TOTAL && !bound.has(cell.slot)) bound.set(cell.slot, fn);
  }
  if (pageIndex === 0) {
    // "Sem vínculo" = sem célula em nenhuma página (issue 16).
    const used = new Set<number>();
    for (const entry of pages) {
      for (const cell of entry.cells) used.add(cell.function);
    }
    let cursor = 0;
    for (const fn of functions) {
      if (used.has(fn.id)) continue;
      while (bound.has(cursor)) cursor += 1;
      if (cursor >= TOTAL) break;
      bound.set(cursor, fn);
      used.add(fn.id);
      cursor += 1;
    }
  }
  const count = Math.max(SLOTS, ...[...bound.keys()].map((slot) => slot + 1));
  return Array.from({ length: Math.min(count, TOTAL) }, (_, index) => bound.get(index));
}
