//! Menu de contexto da célula da grade PLAYBACK (issue 28) — aberto pelo
//! `onContextMenu` de `grid/PlaybackGrid.tsx`; os itens variam com o tipo da
//! função. Renomear/Apagar só trocam a célula para o modo inline (`prompt` e
//! `confirm` não existem no WebView2).

import type { EngineClient, FunctionInfo } from "../../protocol";
import { ContextMenu, type MenuItem } from "./ContextMenu";

export function CellMenu({
  x,
  y,
  fn,
  client,
  onEditMatrix,
  onRename,
  onDelete,
  onClose,
}: {
  x: number;
  y: number;
  fn: FunctionInfo;
  client: EngineClient;
  onEditMatrix: () => void;
  onRename: () => void;
  onDelete: () => void;
  onClose: () => void;
}) {
  const items: MenuItem[] = [];
  if (fn.kind === "Scene") {
    items.push({
      label: "Carregar no programmer",
      onSelect: () => client.send({ cmd: "programmer.load_scene", id: fn.id }),
    });
  }
  if (fn.kind === "RGBMatrix") {
    items.push({ label: "Editar matriz…", onSelect: onEditMatrix });
  }
  items.push({ label: "Renomear…", onSelect: onRename });
  items.push({ label: "Apagar", onSelect: onDelete, danger: true });
  return <ContextMenu x={x} y={y} items={items} onClose={onClose} />;
}
