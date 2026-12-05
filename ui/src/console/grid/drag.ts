//! Drag-and-drop do console (E1): células de função e grupos arrastáveis para
//! a bancada. O payload é o id; o tipo MIME diz o que é.
//!
//! O `draggable` do HTML basta (o WebKit o traduz para `-webkit-user-drag:
//! element`); o que atrapalha é o gesto da caixa de seleção — ver
//! `isDragSource`.

export const FUNCTION_MIME = "application/x-openlights-function";
export const GROUP_MIME = "application/x-openlights-group";
/// Paleta arrastada do pool (issue 03): no fader vira cena vinculada; na
/// célula vazia vira cena naquele slot.
export const PALETTE_MIME = "application/x-openlights-palette";

/// O alvo (ou um ancestral) é fonte de arraste nativa? Num gesto que começa
/// numa célula arrastável, a caixa de seleção não pode chamar
/// `preventDefault`/`setPointerCapture` no `pointermove`: no Chrome isso
/// suprime o `mousemove` que inicia o drag e o `dragstart` nunca acontece.
export function isDragSource(target: EventTarget | null): boolean {
  const element = target as HTMLElement | null;
  const draggable = element?.closest<HTMLElement>("[draggable]");
  return draggable?.draggable === true;
}

export function hasDragType(event: React.DragEvent, mime: string): boolean {
  return Array.from(event.dataTransfer.types).includes(mime);
}

/// Lê o id de um payload de arraste (NaN = inválido; ids começam em 0).
export function dragId(event: React.DragEvent, mime: string): number | null {
  if (!hasDragType(event, mime)) return null;
  const id = Number(event.dataTransfer.getData(mime));
  return Number.isFinite(id) && id >= 0 ? id : null;
}
