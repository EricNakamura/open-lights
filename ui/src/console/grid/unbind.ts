//! Desvincular funções das células (e faders) do console — compartilhado pelo
//! menu de lote, pelo menu da célula e pelo "Mover para página" (issues 21/24).

import type {
  ConsoleFaderInfo,
  ConsolePageInfo,
  EngineClient,
  FunctionInfo,
} from "../../protocol";

/// Remove as funções de todas as páginas (e dos faders, quando pedido). O
/// `exceptPage` deixa a página de destino intacta no "Mover para página".
export function unbindFunctions(
  functions: FunctionInfo[],
  pages: ConsolePageInfo[],
  client: EngineClient,
  options: { exceptPage?: number; faders?: ConsoleFaderInfo[] } = {},
) {
  const ids = new Set(functions.map((fn) => fn.id));
  for (const page of pages) {
    if (page.id === options.exceptPage) continue;
    for (const cell of page.cells) {
      if (!ids.has(cell.function)) continue;
      client.send({
        cmd: "console.set_cell",
        page: page.id,
        slot: cell.slot,
        function: null,
      });
    }
  }
  for (const fader of options.faders ?? []) {
    if (fader.function === null || !ids.has(fader.function)) continue;
    // O `mode` é ignorado quando `function` é null.
    client.send({
      cmd: "console.set_fader",
      slot: fader.slot,
      function: null,
      mode: fader.mode,
      group: null,
    });
  }
}
