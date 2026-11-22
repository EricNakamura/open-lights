import type { WidgetInfo } from "../protocol";

export interface ContextMenuPayloads {
  /// `null` = clique no fundo da VC (frame raiz).
  VC_MENU: { widget: WidgetInfo | null };
}

export type ContextMenuId = keyof ContextMenuPayloads;
export type VCContextMenuPayload = ContextMenuPayloads["VC_MENU"];