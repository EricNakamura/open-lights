//! Visão TÉCNICA do SETUP (referência quadro 05): lote, tabela e conflito.

import { useEffect, useState } from "react";
import type { EngineClient, FixtureDefInfo, FixtureInfo, UniversePatchInfo } from "../../protocol";
import { nextFreeAddress, type PatchConflict } from "../../lib/patch";
import { ReplaceFixtureModal } from "../modals/ReplaceFixtureModal";
import { BulkBar } from "./BulkBar";
import { ConflictAlert } from "../patch/ConflictAlert";
import { TechTable } from "./TechTable";

export function TechView({
  fixtures,
  defs,
  conflicts,
  client,
  onResolve,
  escEnabled,
  locate,
  patch,
}: {
  /// 1-based, como a tela.
  fixtures: FixtureInfo[];
  defs: FixtureDefInfo[];
  conflicts: PatchConflict[];
  client: EngineClient;
  onResolve: () => void;
  escEnabled: boolean;
  locate: number[];
  /// Universos reais do patch (issue 45).
  patch: UniversePatchInfo[];
}) {
  const [selected, setSelected] = useState<Set<number>>(new Set());
  const [replacing, setReplacing] = useState<FixtureInfo | null>(null);
  const rows = [...fixtures].sort((a, b) => a.id - b.id);

  useEffect(() => {
    if (!escEnabled) return;
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key === "Escape") setSelected(new Set());
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [escEnabled]);

  const toggle = (id: number) =>
    setSelected((current) => {
      const next = new Set(current);
      if (next.has(id)) next.delete(id);
      else next.add(id);
      return next;
    });

  const deleteSelected = () => {
    for (const fixture of rows) {
      if (selected.has(fixture.id)) client.send({ cmd: "fixture.delete", id: fixture.id });
    }
    client.send({ cmd: "query.fixtures" });
    setSelected(new Set());
  };

  const deleteOne = (id: number) => {
    client.send({ cmd: "fixture.delete", id });
    client.send({ cmd: "query.fixtures" });
    setSelected((current) => {
      const next = new Set(current);
      next.delete(id);
      return next;
    });
  };

  // Trocar modo em lote (issue 09): os modos vêm das **definições** (`.qxf`) das
  // fixtures selecionadas; com modelos mistos só a interseção. O fallback para
  // o modo atual cobre fixtures sem definição no catálogo.
  const selectedFixtures = rows.filter((fixture) => selected.has(fixture.id));
  const modes = (() => {
    if (selectedFixtures.length === 0) return [];
    const lists = selectedFixtures.map((fixture) => {
      const def = defs.find(
        (candidate) =>
          candidate.manufacturer === fixture.manufacturer &&
          candidate.model === fixture.model,
      );
      return def ? def.modes.map((mode) => mode.name) : [fixture.mode];
    });
    return lists
      .slice(1)
      .reduce((common, list) => common.filter((mode) => list.includes(mode)), lists[0]);
  })();
  const modeHint =
    selectedFixtures.length > 0 && modes.length === 0
      ? "nenhum modo em comum: selecione fixtures do mesmo modelo"
      : undefined;
  const setModeForSelected = (mode: string) => {
    for (const fixture of rows) {
      if (selected.has(fixture.id) && fixture.mode !== mode) {
        client.send({ cmd: "fixture.set_mode", id: fixture.id, mode });
      }
    }
    client.send({ cmd: "query.fixtures" });
    setSelected(new Set());
  };

  // Regra do lote: por universo, o primeiro bloco livre que caiba todos os
  // selecionados (ignorando os próprios selecionados), na ordem das linhas.
  // Se não couber, mantém o menor endereço atual como base.
  const resequenceSelected = () => {
    const picked = rows.filter((fixture) => selected.has(fixture.id));
    const universes = [...new Set(picked.map((fixture) => fixture.universe))].sort((a, b) => a - b);
    for (const universe of universes) {
      const inside = picked.filter((fixture) => fixture.universe === universe);
      const others = fixtures.filter(
        (fixture) => fixture.universe === universe && !selected.has(fixture.id),
      );
      const total = inside.reduce((sum, fixture) => sum + fixture.channels, 0);
      let address =
        nextFreeAddress(others, universe, total) ??
        Math.min(...inside.map((fixture) => fixture.address));
      for (const fixture of inside) {
        client.send({
          cmd: "fixture.set_patch",
          id: fixture.id,
          universe: universe - 1,
          address: address - 1,
        });
        address += fixture.channels;
      }
    }
    client.send({ cmd: "query.fixtures" });
    setSelected(new Set());
  };

  return (
    <div className="flex min-h-0 flex-1 flex-col gap-3 px-4 pt-4 pb-3">
      <BulkBar
        count={selected.size}
        modes={modes}
        modeHint={modeHint}
        onResequence={resequenceSelected}
        onDelete={deleteSelected}
        onSetMode={setModeForSelected}
      />
      <TechTable
        fixtures={fixtures}
        defs={defs}
        conflicts={conflicts}
        selected={selected}
        onToggle={toggle}
        onDelete={deleteOne}
        onReplace={setReplacing}
        client={client}
        locate={locate}
        patch={patch}
      />
      {conflicts.length > 0 && <ConflictAlert conflicts={conflicts} onResolve={onResolve} />}
      {replacing && (
        <ReplaceFixtureModal
          fixtures={[replacing]}
          defs={defs}
          client={client}
          onClose={() => setReplacing(null)}
        />
      )}
    </div>
  );
}