import type { EngineClient } from "../protocol";
import VCContextMenu from "./VCContextMenu";

/// Ponto único de montagem dos menus de contexto (um `<Menu>` por id).
export default function ContextMenuRenderer({ client }: { client: EngineClient }) {
  return <VCContextMenu client={client} />;
}