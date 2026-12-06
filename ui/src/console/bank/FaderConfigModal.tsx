//! Configuração de um fader de playback da bancada: função alvo e modo
//! (intensidade/Master, Temp = mistura de todos os canais, velocidade) ou
//! Group Master (E1). Temp só aceita cena e velocidade só cena/matriz — mesma
//! regra do engine.

import { useState } from "react";
import type {
  ConsoleFaderInfo,
  ConsoleFaderMode,
  FunctionInfo,
  GroupInfo,
} from "../../protocol";
import { Modal } from "../../setup/modals/Modal";

const MODES: { value: ConsoleFaderMode; label: string; hint: string }[] = [
  {
    value: "intensity",
    label: "Intensidade",
    hint: "Master: o fader escala só o dimmer; 0 para a função.",
  },
  {
    value: "temp",
    label: "Temp",
    hint: "Mistura todos os canais entre o palco atual e a cena (crossfade).",
  },
  {
    value: "speed",
    label: "Velocidade",
    hint: "Escala o fade/tempo da cena ou matriz (0,25× a 4×).",
  },
  {
    value: "group",
    label: "Group Master",
    hint: "Master de intensidade do grupo (0% apaga, 100% sem master).",
  },
  {
    value: "speed_master",
    label: "Speed Master",
    hint: "Escala a velocidade de todos os EFX/Chaser/RGBMatrix (50% ≈ 1× · 100% = 4× · 0% congela).",
  },
  {
    value: "size_master",
    label: "Size Master",
    hint: "Escala a amplitude dos EFX (0% = centro, 100% = cheio).",
  },
];

export function FaderConfigModal({
  slot,
  fader,
  functions,
  groups,
  onSave,
  onRemove,
  onClose,
}: {
  slot: number;
  fader?: ConsoleFaderInfo;
  functions: FunctionInfo[];
  groups: GroupInfo[];
  onSave: (functionId: number | null, mode: ConsoleFaderMode, group: number | null) => void;
  onRemove: () => void;
  onClose: () => void;
}) {
  const [mode, setMode] = useState<ConsoleFaderMode>(fader?.mode ?? "intensity");
  const [functionId, setFunctionId] = useState<number | null>(fader?.function ?? null);
  const [groupId, setGroupId] = useState<number | null>(fader?.group ?? null);
  const allowed = functions.filter((fn) =>
    mode === "temp"
      ? fn.kind === "Scene"
      : mode === "speed"
        ? fn.kind === "Scene" || fn.kind === "RGBMatrix"
        : true,
  );
  const selected = allowed.some((fn) => fn.id === functionId)
    ? functionId
    : (allowed[0]?.id ?? null);
  const selectedGroup = groups.some((group) => group.id === groupId)
    ? groupId
    : (groups[0]?.id ?? null);
  const hint = MODES.find((entry) => entry.value === mode)?.hint;
  const isGroup = mode === "group";
  const isMaster = mode === "speed_master" || mode === "size_master";
  const canSave = isMaster || (isGroup ? selectedGroup !== null : selected !== null);

  return (
    <Modal title={`Fader ${slot + 1}`} width="w-[460px]" onClose={onClose}>
      <div className="flex flex-col gap-3">
        <label className="flex flex-col gap-1 text-[9px] tracking-[0.08em] text-dim uppercase">
          Modo
          <select
            aria-label="Modo do fader"
            value={mode}
            onChange={(event) => setMode(event.target.value as ConsoleFaderMode)}
            className="h-8 rounded border border-line bg-field px-2 text-[11px] text-ink"
          >
            {MODES.map((entry) => (
              <option key={entry.value} value={entry.value}>
                {entry.label}
              </option>
            ))}
          </select>
        </label>
        {hint && <p className="text-[10px] leading-snug text-dim">{hint}</p>}

        {isMaster ? (
          <p className="text-[10px] leading-snug text-dim">
            Master global: não precisa de função nem grupo.
          </p>
        ) : isGroup ? (
          <label className="flex flex-col gap-1 text-[9px] tracking-[0.08em] text-dim uppercase">
            Grupo
            <select
              aria-label="Grupo do fader"
              value={selectedGroup ?? ""}
              onChange={(event) => setGroupId(Number(event.target.value))}
              className="h-8 rounded border border-line bg-field px-2 text-[11px] text-ink"
            >
              {groups.length === 0 && <option value="">sem grupos no show</option>}
              {groups.map((group) => (
                <option key={group.id} value={group.id}>
                  {group.name} · {group.fixtures.length}
                </option>
              ))}
            </select>
          </label>
        ) : (
          <label className="flex flex-col gap-1 text-[9px] tracking-[0.08em] text-dim uppercase">
            Função
            <select
              aria-label="Função do fader"
              value={selected ?? ""}
              onChange={(event) => setFunctionId(Number(event.target.value))}
              className="h-8 rounded border border-line bg-field px-2 text-[11px] text-ink"
            >
              {allowed.length === 0 && <option value="">sem função compatível</option>}
              {allowed.map((fn) => (
                <option key={fn.id} value={fn.id}>
                  {fn.name} · {fn.kind}
                </option>
              ))}
            </select>
          </label>
        )}

        <div className="mt-2 flex items-center justify-between gap-2">
          {fader ? (
            <button
              type="button"
              onClick={onRemove}
              className="h-8 cursor-pointer rounded border border-danger/60 px-3 text-[9px] font-medium tracking-[0.08em] text-danger uppercase hover:bg-danger/10"
            >
              Remover
            </button>
          ) : (
            <span />
          )}
          <div className="flex gap-2">
            <button
              type="button"
              onClick={onClose}
              className="h-8 cursor-pointer rounded border border-line px-3 text-[9px] font-medium tracking-[0.08em] text-ink-label uppercase hover:border-hover"
            >
              Cancelar
            </button>
            <button
              type="button"
              disabled={!canSave}
              onClick={() => {
                if (isMaster) onSave(null, mode, null);
                else if (isGroup) onSave(null, "group", selectedGroup);
                else if (selected !== null) onSave(selected, mode, null);
              }}
              className="h-8 cursor-pointer rounded bg-edit px-4 text-[9px] font-medium tracking-[0.08em] text-app uppercase disabled:cursor-not-allowed disabled:opacity-40"
            >
              Salvar
            </button>
          </div>
        </div>
      </div>
    </Modal>
  );
}
