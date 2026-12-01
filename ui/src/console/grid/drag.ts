//! Drag-and-drop do console (E1): células de função e grupos arrastáveis para
//! a bancada. O payload é o id; o tipo MIME diz o que é.

export const FUNCTION_MIME = "application/x-openlights-function";
export const GROUP_MIME = "application/x-openlights-group";

export function hasDragType(event: React.DragEvent, mime: string): boolean {
  return Array.from(event.dataTransfer.types).includes(mime);
}

/// Lê o id de um payload de arraste (NaN = inválido; ids começam em 0).
export function dragId(event: React.DragEvent, mime: string): number | null {
  if (!hasDragType(event, mime)) return null;
  const id = Number(event.dataTransfer.getData(mime));
  return Number.isFinite(id) && id >= 0 ? id : null;
}
