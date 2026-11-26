//! Assistente de primeira abertura (referência quadro 06): "Seu palco está
//! pronto!" — gera o console automático (issue 14) ou começa com tela limpa.

import type { EngineClient } from "../../protocol";
import { Modal } from "./Modal";

export function FirstRunModal({
  client,
  onClose,
}: {
  client: EngineClient;
  onClose: () => void;
}) {
  return (
    <Modal title="Seu palco está pronto!" width="w-[480px]" onClose={onClose}>
      <p className="text-[11px] text-muted">Como deseja começar?</p>

      <div className="mt-3 rounded-md border border-edit/60 bg-edit/10 px-4 py-3">
        <button
          type="button"
          title="Gera os grupos, as cenas e a página do console a partir das fixtures patchadas"
          onClick={() => {
            client.send({ cmd: "console.generate" });
            onClose();
          }}
          className="flex w-full cursor-pointer items-center gap-2 text-left text-[11px] font-medium tracking-[0.06em] text-edit uppercase hover:text-edit/80"
        >
          <span aria-hidden>▲</span> Gerar console automático
        </button>
        <ul className="mt-2 flex flex-col gap-1 text-[10px] text-ink-label">
          {[
            "Pools de grupos: Palco, Frente, Aéreo, Piso",
            "Um fader de Master Dimmer para cada grupo",
            "4 cenas: Branco Quente, Azul Culto, Roxo/Magenta, Strobo Rápido",
          ].map((line) => (
            <li key={line} className="flex gap-1.5">
              <span aria-hidden className="text-edit">
                •
              </span>
              {line}
            </li>
          ))}
        </ul>
      </div>

      <button
        type="button"
        onClick={onClose}
        className="mt-3 w-full cursor-pointer rounded-md border border-line bg-control px-4 py-3 text-left hover:border-hover"
      >
        <span className="block text-[11px] font-medium tracking-[0.06em] text-ink uppercase">
          Começar com tela limpa
        </span>
        <span className="mt-1 block text-[10px] text-dim">
          Mantém só os pools de grupos e deixa a grade do console vazia para montagem manual.
        </span>
      </button>
    </Modal>
  );
}