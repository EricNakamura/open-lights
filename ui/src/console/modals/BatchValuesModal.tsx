//! Valores em lote (issue 15): grava os valores staged do programmer nas cenas
//! selecionadas. Cada par fixture/canal vira um `scene.set_value` por cena — o
//! que não está no programmer fica como está na cena (merge).

import type { EngineClient, ProgrammerValue } from "../../protocol";
import { Modal } from "../../setup/modals/Modal";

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
    for (const id of sceneIds) {
      for (const value of values) {
        client.send({
          cmd: "scene.set_value",
          id,
          fixture: value.fixture,
          channel: value.channel,
          value: value.value,
        });
      }
    }
    onClose();
  };
  return (
    <Modal
      title="Valores do programmer"
      width="w-[460px]"
      onClose={onClose}
      footer={
        <>
          <button
            type="button"
            onClick={onClose}
            className="h-8 cursor-pointer rounded border border-line px-3 text-[9px] font-medium tracking-[0.08em] text-ink-label uppercase hover:border-hover"
          >
            Cancelar
          </button>
          <button
            type="button"
            disabled={!canApply}
            onClick={apply}
            className="h-8 cursor-pointer rounded bg-edit px-4 text-[9px] font-medium tracking-[0.08em] text-app uppercase disabled:cursor-not-allowed disabled:opacity-40"
          >
            Aplicar
          </button>
        </>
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
