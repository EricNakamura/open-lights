import { contextMenu } from "react-contexify";
import type { ContextMenuId, ContextMenuPayloads } from "./contextMenusTypes";

export default function openContextMenu<T extends ContextMenuId>(
  id: T,
  event: React.MouseEvent,
  props: ContextMenuPayloads[T],
) {
  event.preventDefault();
  event.stopPropagation();

  contextMenu.show({ id, event, props });
}