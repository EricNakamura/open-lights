// Quarentena (issue 22): menus de contexto da VC clássica; fora do app junto
// com a tela (ver ui/src/screens/VirtualConsole.tsx).
import type { EngineClient } from "../protocol";
import VCContextMenu from "./VCContextMenu";

/// Ponto único de montagem dos menus de contexto (um `<Menu>` por id).
export default function ContextMenuRenderer({ client }: { client: EngineClient }) {
  return <VCContextMenu client={client} />;
}