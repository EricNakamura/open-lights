//! Menu de contexto da célula da grade PLAYBACK — a definição do menu (issues
//! 28/29): itens e ações por tipo da função. O renderer vem da lib local
//! `@openlights/context-menu` (`ui/packages/context-menu/`); aberto pelo
//! `onContextMenu` de `grid/PlaybackGrid.tsx`.
//! Renomear/Apagar só trocam a célula para o modo inline (`prompt` e `confirm`
//! não existem no WebView2).

import type { EngineClient, FunctionInfo } from "../../protocol";
import { ContextMenu, type MenuItem } from "@openlights/context-menu";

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
  return (
    <ContextMenu
      x={x}
      y={y}
      items={items}
      label={`Ações de «${fn.name}»`}
      onClose={onClose}
    />
  );
}
