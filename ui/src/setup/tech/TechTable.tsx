//! Tabela densa do SETUP técnico (referência quadro 05). NOME/PATCH/MODO
//! commitam no blur/Enter; o engine devolve `fixtures.list` depois da edição.

import { useEffect, useState } from "react";
import type {
  EngineClient,
  FixtureDefInfo,
  FixtureInfo,
  UniversePatchInfo,
} from "../../protocol";
import type { PatchConflict } from "../../lib/patch";
import { formatPatch, knownUniverses, parsePatch } from "../format";

export function TechTable({
  fixtures,
  defs,
  conflicts,
  selected,
  onToggle,
  onDelete,
  onReplace,
  client,
  locate,
  patch,
}: {
  /// 1-based, como a tela.
  fixtures: FixtureInfo[];
  defs: FixtureDefInfo[];
  conflicts: PatchConflict[];
  selected: Set<number>;
  onToggle: (id: number) => void;
  onDelete: (id: number) => void;
  onReplace: (fixture: FixtureInfo) => void;
  client: EngineClient;
  locate: number[];
  /// Universos reais do patch (issue 45).
  patch: UniversePatchInfo[];
}) {
  const rows = [...fixtures].sort((a, b) => a.id - b.id);
  const known = knownUniverses(patch);
  const conflictIds = new Set(
    conflicts.flatMap((conflict) => [conflict.winner.id, conflict.loser.id]),
  );

  return (
    <div className="min-h-0 flex-1 overflow-auto rounded-md border border-line bg-surface">
      {rows.length === 0 ? (
        <p className="px-4 py-6 text-[10px] text-dim">nenhum aparelho patchado</p>
      ) : (
        <table className="w-full min-w-[1240px] table-fixed border-collapse">
          <thead className="sticky top-0 z-10 bg-surface">
            <tr className="border-b border-line text-left text-[9px] text-muted">
              <th className="w-8 px-2 py-2">cb</th>
              <th className="w-12 px-2 py-2">FID</th>
              <th className="w-[280px] px-2 py-2">NOME</th>
              <th className="w-[300px] px-2 py-2">FIXTURE / MODO</th>
              <th className="w-[80px] px-2 py-2">PATCH (UNIV.CH)</th>
              <th className="w-[58px] px-2 py-2">CANAIS</th>
              <th className="w-[58px] px-2 py-2">INV PAN</th>
              <th className="w-[58px] px-2 py-2">INV TILT</th>
              <th className="w-[58px] px-2 py-2">SWAP P/T</th>
              <th className="w-[90px] px-2 py-2">CURVA DIMMER</th>
              <th className="w-[220px] px-2 py-2">AÇÕES</th>
            </tr>
          </thead>
          <tbody>
            {rows.map((fixture) => (
              <TechRow
                key={fixture.id}
                fixture={fixture}
                defs={defs}
                conflict={conflictIds.has(fixture.id)}
                selected={selected.has(fixture.id)}
                onToggle={() => onToggle(fixture.id)}
                onDelete={() => onDelete(fixture.id)}
                onReplace={() => onReplace(fixture)}
                client={client}
                located={locate.includes(fixture.id)}
                known={known}
              />
            ))}
          </tbody>
        </table>
      )}
    </div>
  );
}

function TechRow({
  fixture,
  defs,
  conflict,
  selected,
  onToggle,
  onDelete,
  onReplace,
  client,
  located,
  known,
}: {
  fixture: FixtureInfo;
  defs: FixtureDefInfo[];
  conflict: boolean;
  selected: boolean;
  onToggle: () => void;
  onDelete: () => void;
  onReplace: () => void;
  client: EngineClient;
  located: boolean;
  /// Universos existentes (issue 45).
  known: Set<number>;
}) {
  const [name, setName] = useState(fixture.name);
  const [patch, setPatch] = useState(formatPatch(fixture.universe, fixture.address));
  // Excluir em 2 toques (issue 40) — `fixture.delete` limpa cenas, sem undo.
  const [armed, setArmed] = useState(false);

  // ChannelModifiers da definição — colunas somente-leitura (issue 23).
  const channels = fixture.modifiers ?? [];
  const hasPanInvert = channels.some((mods) => mods.includes("Pan:Invert"));
  const hasTiltInvert = channels.some((mods) => mods.includes("Tilt:Invert"));
  const hasSwap = channels.some((mods) => mods.some((mod) => mod.endsWith(":Swap") || mod === "Swap"));
  const hasCurve = channels.some((mods) => mods.some((mod) => mod.endsWith(":Curve") || mod === "Curve"));

  useEffect(() => setName(fixture.name), [fixture.name]);
  useEffect(
    () => setPatch(formatPatch(fixture.universe, fixture.address)),
    [fixture.universe, fixture.address],
  );

  const commitName = () => {
    const trimmed = name.trim();
    if (trimmed === "" || trimmed === fixture.name) {
      setName(fixture.name);
      return;
    }
    client.send({ cmd: "fixture.set_patch", id: fixture.id, name: trimmed });
  };

  const commitPatch = () => {
    const parsed = parsePatch(patch);
    if (parsed === null || !known.has(parsed.universe)) {
      // Universo inexistente (issue 45): reverte em vez de enviar ao engine.
      setPatch(formatPatch(fixture.universe, fixture.address));
      return;
    }
    if (parsed.universe === fixture.universe && parsed.address === fixture.address) return;
    client.send({
      cmd: "fixture.set_patch",
      id: fixture.id,
      universe: parsed.universe - 1,
      address: parsed.address - 1,
    });
  };

  const definition = defs.find(
    (def) => def.manufacturer === fixture.manufacturer && def.model === fixture.model,
  );
  const modes = definition?.modes ?? [];
  const options = modes.some((mode) => mode.name === fixture.mode)
    ? modes
    : [{ name: fixture.mode, channels: fixture.channels }, ...modes];
  const label = fixture.name || `Fixture ${fixture.id}`;

  return (
    <tr
      className={`text-[10px] hover:bg-control/40 ${
        selected ? "border-y border-edit bg-edit/10" : "border-b border-line"
      }`}
    >
      <td className="px-2 py-1.5">
        <input
          type="checkbox"
          checked={selected}
          onChange={onToggle}
          aria-label={`Selecionar ${label}`}
          className="h-3.5 w-3.5 accent-edit"
        />
      </td>
      <td className="px-2 py-1.5 font-mono text-[10px] text-dim">{fixture.id}</td>
      <td className="px-2 py-1.5">
        <input
          value={name}
          aria-label={`Nome da fixture ${fixture.id}`}
          onChange={(event) => setName(event.target.value)}
          onBlur={commitName}
          onKeyDown={(event) => {
            if (event.key === "Enter") event.currentTarget.blur();
          }}
          className="h-6 w-full rounded border border-line bg-field px-1.5 text-[10px] text-ink outline-none focus:border-hover"
        />
      </td>
      <td className="px-2 py-1.5">
        <div className="flex items-center gap-2">
          <span className="min-w-0 flex-1 truncate text-[10px] text-ink" title={fixture.manufacturer}>
            {fixture.model || "Sem modelo"}
          </span>
          <select
            value={fixture.mode}
            aria-label={`Modo da fixture ${fixture.id}`}
            title={definition ? undefined : `Definição ${fixture.manufacturer}/${fixture.model} não carregada`}
            onChange={(event) =>
              client.send({ cmd: "fixture.set_mode", id: fixture.id, mode: event.target.value })
            }
            className={`h-6 w-[76px] rounded border bg-field px-1 text-[10px] text-ink-label ${
              definition ? "border-line" : "border-danger/60 text-danger"
            }`}
          >
            {options.map((mode) => (
              <option key={mode.name} value={mode.name}>
                {mode.name}
              </option>
            ))}
          </select>
        </div>
      </td>
      <td className="px-2 py-1.5">
        <input
          value={patch}
          aria-label={`Patch da fixture ${fixture.id}`}
          data-conflict={conflict}
          onChange={(event) => setPatch(event.target.value)}
          onBlur={commitPatch}
          onKeyDown={(event) => {
            if (event.key === "Enter") event.currentTarget.blur();
          }}
          className={`h-6 w-full rounded border border-line bg-field px-1.5 font-mono text-[10px] outline-none focus:border-hover ${
            conflict ? "text-danger" : "text-ink"
          }`}
        />
      </td>
      <td className="px-2 py-1.5 font-mono text-[10px] text-dim">{fixture.channels} ch</td>
      <td className="px-2 py-1.5">
        <span className="font-mono text-[10px] text-edit" title="Definição do aparelho (SETUP › FIXTURES)" aria-label={`Inverter pan de ${label}`}>{hasPanInvert ? "✓" : "—"}</span>
      </td>
      <td className="px-2 py-1.5">
        <span className="font-mono text-[10px] text-edit" title="Definição do aparelho (SETUP › FIXTURES)" aria-label={`Inverter tilt de ${label}`}>{hasTiltInvert ? "✓" : "—"}</span>
      </td>
      <td className="px-2 py-1.5">
        <span className="font-mono text-[10px] text-edit" title="Definição do aparelho (SETUP › FIXTURES)" aria-label={`Swapar pan/tilt de ${label}`}>{hasSwap ? "✓" : "—"}</span>
      </td>
      <td className="px-2 py-1.5">
        <span className="font-mono text-[10px] text-dim" title="Definição do aparelho (SETUP › FIXTURES)" aria-label={`Curva dimmer de ${label}`}>{hasCurve ? "Curve" : "Linear"}</span>
      </td>
      <td className="px-2 py-1.5">
        <div className="flex flex-wrap items-center gap-1">
          <button
            type="button"
            onClick={() =>
              client.send({ cmd: "fixture.locate", fixtures: [fixture.id], on: !located })
            }
            aria-label={`Locate ${label}`}
            title={located ? "Desligar o locate" : "Locate a 100%"}
            className={`h-6 rounded border px-1.5 text-[9px] uppercase ${
              located
                ? "border-accent bg-accent/15 text-accent"
                : "border-line text-edit hover:bg-edit/10"
            }`}
          >
            Locate
          </button>
          <button
            type="button"
            onClick={onReplace}
            aria-label={`Substituir ${label}`}
            title="Trocar fabricante/modelo/modo mantendo nome e patch"
            className="h-6 cursor-pointer rounded border border-line px-1.5 text-[9px] text-ink-label uppercase hover:border-hover hover:text-ink"
          >
            Substituir
          </button>
          {armed ? (
            <>
              <button
                type="button"
                aria-label={`Confirmar excluir ${label}`}
                title="cenas que usam ele perdem os valores"
                onClick={() => {
                  onDelete();
                  setArmed(false);
                }}
                className="h-6 cursor-pointer rounded bg-danger px-1.5 text-[9px] text-app uppercase"
              >
                Excluir
              </button>
              <button
                type="button"
                aria-label={`Cancelar excluir ${label}`}
                onClick={() => setArmed(false)}
                className="h-6 w-6 cursor-pointer rounded border border-line bg-control text-[9px] text-dim"
              >
                ✕
              </button>
            </>
          ) : (
            <button
              type="button"
              aria-label={`Excluir ${label}`}
              onClick={() => setArmed(true)}
              className="h-6 cursor-pointer rounded border border-danger/50 px-1.5 text-[9px] text-danger uppercase hover:bg-danger/10"
            >
              Excluir
            </button>
          )}
        </div>
      </td>
    </tr>
  );
}