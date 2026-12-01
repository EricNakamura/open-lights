//! Valores em lote (issue 15): grava os valores staged do programmer nas cenas
//! selecionadas. Um único `scene.set_values` (issue 19) — o host emite um
//! `scene_state` por cena; o que não está no programmer fica como está (merge).

import type { EngineClient, ProgrammerValue } from "../../protocol";
import { Modal } from "../../setup/modals/Modal";
import { ModalFooter } from "./fields";

export function BatchValuesModal({
  sceneIds,
  values,
  client,
  onClose,
}: {
  sceneIds: number[];
  values: ProgrammerValue[];
  client: EngineClient;
  onClose: () => void;
}) {
  const canApply = sceneIds.length > 0 && values.length > 0;
  const apply = () => {
    client.send({ cmd: "scene.set_values", ids: sceneIds, values });
    onClose();
  };
  return (
    <Modal
      title="Valores do programmer"
      width="w-[460px]"
      onClose={onClose}
      footer={
        <ModalFooter onCancel={onClose} label="Aplicar" onApply={apply} disabled={!canApply} />
      }
    >
      {sceneIds.length === 0 ? (
        <p className="text-[11px] text-dim">
          Nenhuma cena selecionada — só cenas recebem valores.
        </p>
      ) : values.length === 0 ? (
        <p className="text-[11px] text-dim">
          Nenhum valor no programmer. Selecione aparelhos e ajuste dimmer, cor ou
          posição antes de aplicar.
        </p>
      ) : (
        <>
          <p className="text-[11px] text-ink-label">
            <span className="font-mono text-ink">{values.length}</span>{" "}
            {values.length === 1 ? "valor" : "valores"} do programmer em{" "}
            <span className="font-mono text-ink">{sceneIds.length}</span>{" "}
            {sceneIds.length === 1 ? "cena" : "cenas"}.
          </p>
          <p className="mt-1 text-[9px] text-dim">
            Os canais que não estão no programmer ficam como estão na cena.
          </p>
        </>
      )}
    </Modal>
  );
}
