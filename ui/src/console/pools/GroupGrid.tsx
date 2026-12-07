//! Grade do grupo (QLC+ `FixtureGroup`): X×Y de heads numa matriz, à la
//! grandMA3. Clicar numa célula seleciona a fixture (Shift/Cmd/Ctrl alterna),
//! os cabeçalhos selecionam linha/coluna inteiras, arrastar uma célula sobre
//! outra troca as posições e X/Y + Aplicar reorganiza a matriz em colunas.

import { useEffect, useState } from "react";
import type { FixtureInfo, GroupHeadInfo, GroupInfo } from "../../protocol";

const CELL_MIME = "application/x-openlights-group-cell";

function headsOf(group: GroupInfo): GroupHeadInfo[] {
  if (group.heads && group.heads.length > 0) {
    return [...group.heads].sort((a, b) => a.y - b.y || a.x - b.x);
  }
  // Estado fake/antigo sem heads: reconstitui em linhas do tamanho declarado.
  const width = Math.max(group.size.x, 1);
  return group.fixtures.map((fixture, index) => ({
    x: index % width,
    y: Math.floor(index / width),
    fixture,
    head: 0,
  }));
}

function gridSize(group: GroupInfo, heads: GroupHeadInfo[]) {
  return {
    x: Math.max(group.size.x, ...heads.map((head) => head.x + 1), 1),
    y: Math.max(group.size.y, ...heads.map((head) => head.y + 1), 1),
  };
}

function unique(values: number[]): number[] {
  return [...new Set(values)];
}

export function GroupGrid({
  group,
  fixtures,
  selection,
  onClose,
  onSelect,
  onSetLayout,
}: {
  group: GroupInfo;
  fixtures: FixtureInfo[];
  selection: number[];
  onClose: () => void;
  onSelect: (fixtures: number[], additive: boolean) => void;
  onSetLayout: (size: { x: number; y: number }, heads: GroupHeadInfo[]) => void;
}) {
  const heads = headsOf(group);
  const grid = gridSize(group, heads);
  const [cols, setCols] = useState(grid.x);
  const [rows, setRows] = useState(grid.y);
  const [error, setError] = useState("");
  // Célula escolhida por último: alvo do Remover (o clique também seleciona a
  // fixture no programmer).
  const [picked, setPicked] = useState<{ x: number; y: number } | null>(null);
  const selected = new Set(selection);
  const byId = new Map(fixtures.map((fixture) => [fixture.id, fixture]));
  const inGroup = new Set(group.fixtures);
  const available = fixtures.filter((fixture) => !inGroup.has(fixture.id));

  // O estado do grupo muda depois do Aplicar/arrastar (groups.list): re-sincroniza.
  useEffect(() => {
    const next = gridSize(group, headsOf(group));
    setCols(next.x);
    setRows(next.y);
    setError("");
  }, [group.id, group.size.x, group.size.y, group.heads]);

  const cell = (x: number, y: number) =>
    heads.find((head) => head.x === x && head.y === y);
  const fixtureName = (head: GroupHeadInfo) =>
    byId.get(head.fixture)?.name ?? `Fixture ${head.fixture}`;
  const rowFixtures = (y: number) =>
    unique(heads.filter((head) => head.y === y).map((head) => head.fixture));
  const columnFixtures = (x: number) =>
    unique(heads.filter((head) => head.x === x).map((head) => head.fixture));

  const droppedHead = picked ? cell(picked.x, picked.y) : undefined;

  // Primeira célula livre; grade cheia ganha uma linha.
  const firstFree = (keep: GroupHeadInfo[]) => {
    for (let y = 0; y < grid.y; y++) {
      for (let x = 0; x < grid.x; x++) {
        if (!keep.some((head) => head.x === x && head.y === y)) return { x, y };
      }
    }
    return { x: 0, y: grid.y };
  };

  // Adicionar aparelho do show à grade (head 0; a próxima célula livre).
  const add = (fixture: number) => {
    const target = firstFree(heads);
    const next = [...heads, { ...target, fixture, head: 0 }];
    onSetLayout(
      { x: Math.max(grid.x, target.x + 1), y: Math.max(grid.y, target.y + 1) },
      next,
    );
    setPicked(target);
  };

  // Remover o head da célula escolhida (sai do grupo).
  const remove = () => {
    if (!picked || !droppedHead) return;
    onSetLayout(
      grid,
      heads.filter((head) => !(head.x === picked.x && head.y === picked.y)),
    );
    setPicked(null);
  };

  // Arrastar troca duas células (ou move para uma vazia).
  const drop = (from: string, to: string) => {
    const [fromX, fromY] = from.split(",").map(Number);
    const [toX, toY] = to.split(",").map(Number);
    const source = heads.find((head) => head.x === fromX && head.y === fromY);
    if (!source || (fromX === toX && fromY === toY)) return;
    const target = heads.find((head) => head.x === toX && head.y === toY);
    const next = heads.map((head) => {
      if (head === source) return { ...head, x: toX, y: toY };
      if (head === target) return { ...head, x: fromX, y: fromY };
      return head;
    });
    onSetLayout(grid, next);
  };

  // Reorganiza a grade em X colunas × Y linhas (ordem atual em (y, x)).
  const apply = () => {
    if (cols < 1 || rows < 1) {
      setError("X e Y precisam ser ≥ 1");
      return;
    }
    if (cols * rows < heads.length) {
      setError(`${cols}×${rows} comporta ${cols * rows}; o grupo tem ${heads.length} heads`);
      return;
    }
    const laid = heads.map((head, index) => ({
      ...head,
      x: index % cols,
      y: Math.floor(index / cols),
    }));
    onSetLayout({ x: cols, y: rows }, laid);
    setError("");
  };

  return (
    <div
      className="fixed inset-0 z-50 flex items-center justify-center bg-app/70"
      onClick={onClose}
    >
      <div
        role="dialog"
        aria-label={`Grade de ${group.name}`}
        className="flex max-h-[80vh] w-[min(720px,92vw)] flex-col rounded-lg border border-line bg-surface p-3"
        onClick={(event) => event.stopPropagation()}
      >
        <div className="flex items-center justify-between gap-2">
          <p className="text-[10px] tracking-[0.08em] text-muted uppercase">
            Grade · {group.name} · {grid.x}×{grid.y}
          </p>
          <button
            type="button"
            aria-label="Fechar grade"
            onClick={onClose}
            className="h-6 w-7 cursor-pointer rounded border border-line bg-control text-[9px] text-dim"
          >
            ✕
          </button>
        </div>

        <div className="mt-2 min-h-0 flex-1 overflow-auto">
          <div
            className="grid gap-1"
            style={{ gridTemplateColumns: `28px repeat(${grid.x}, minmax(64px, 1fr))` }}
          >
            <button
              type="button"
              aria-label="Selecionar tudo"
              onClick={(event) =>
                onSelect(unique(heads.map((head) => head.fixture)), event.shiftKey)
              }
              title="Selecionar todos os aparelhos do grupo"
              className="h-6 cursor-pointer rounded border border-line bg-control text-[8px] text-dim uppercase"
            >
              Tudo
            </button>
            {Array.from({ length: grid.x }, (_, x) => (
              <button
                key={`col-${x}`}
                type="button"
                aria-label={`Selecionar coluna ${x + 1}`}
                onClick={(event) => onSelect(columnFixtures(x), event.shiftKey)}
                className="h-6 cursor-pointer rounded border border-line bg-control text-[9px] text-dim hover:border-edit"
              >
                {x + 1}
              </button>
            ))}
            {Array.from({ length: grid.y }, (_, y) => (
              <div key={`row-${y}`} className="contents">
                <button
                  type="button"
                  aria-label={`Selecionar linha ${y + 1}`}
                  onClick={(event) => onSelect(rowFixtures(y), event.shiftKey)}
                  className="h-10 cursor-pointer rounded border border-line bg-control text-[9px] text-dim hover:border-edit"
                >
                  {y + 1}
                </button>
                {Array.from({ length: grid.x }, (_, x) => {
                  const head = cell(x, y);
                  const active = head !== undefined && selected.has(head.fixture);
                  const name = head ? fixtureName(head) : "";
                  return (
                    <button
                      key={`${x},${y}`}
                      type="button"
                      data-cell={`${x},${y}`}
                      draggable={head !== undefined}
                      onDragStart={(event) => {
                        if (!head) return;
                        event.dataTransfer.setData(CELL_MIME, `${x},${y}`);
                        event.dataTransfer.effectAllowed = "move";
                      }}
                      onDragOver={(event) => {
                        if (event.dataTransfer.types.includes(CELL_MIME)) {
                          event.preventDefault();
                          event.dataTransfer.dropEffect = "move";
                        }
                      }}
                      onDrop={(event) => {
                        const from = event.dataTransfer.getData(CELL_MIME);
                        if (!from) return;
                        event.preventDefault();
                        drop(from, `${x},${y}`);
                      }}
                      onClick={(event) => {
                        if (!head) return;
                        setPicked({ x, y });
                        onSelect(
                          [head.fixture],
                          event.shiftKey || event.metaKey || event.ctrlKey,
                        );
                      }}
                      aria-disabled={!head}
                      aria-label={
                        head
                          ? `Célula ${x + 1},${y + 1} · ${name}${head.head > 0 ? ` H${head.head}` : ""}`
                          : `Célula ${x + 1},${y + 1} vazia`
                      }
                      aria-pressed={head ? active : undefined}
                      title={
                        head
                          ? `${name}${head.head > 0 ? ` · head ${head.head}` : ""} · arraste para trocar`
                          : "célula vazia"
                      }
                      className={`flex h-10 min-w-0 flex-col items-center justify-center rounded border px-1 text-[9px] ${
                        active
                          ? "border-select bg-select/20 text-ink"
                          : head
                            ? "cursor-grab border-line bg-control text-ink-label hover:border-edit"
                            : "border-dashed border-line/60 bg-field/40"
                      } ${picked?.x === x && picked?.y === y ? "ring-1 ring-select" : ""}`}
                    >
                      <span className="w-full truncate text-center leading-tight">{name}</span>
                      {head && head.head > 0 && (
                        <span className="font-mono text-[8px] text-dim">H{head.head}</span>
                      )}
                    </button>
                  );
                })}
              </div>
            ))}
          </div>
        </div>

        <div className="mt-3 flex flex-wrap items-center gap-2 border-t border-line pt-2">
          <select
            value=""
            aria-label="Adicionar aparelho"
            onChange={(event) => {
              if (event.target.value) add(Number(event.target.value));
            }}
            disabled={available.length === 0}
            title={
              available.length === 0
                ? "todos os aparelhos do show já estão no grupo"
                : "adiciona ao grupo na primeira célula livre"
            }
            className="h-7 max-w-[220px] cursor-pointer rounded border border-line bg-control px-1 text-[10px] text-ink disabled:cursor-not-allowed disabled:opacity-50"
          >
            <option value="">+ Adicionar aparelho…</option>
            {available.map((fixture) => (
              <option key={fixture.id} value={fixture.id}>
                {fixture.name}
              </option>
            ))}
          </select>
          <button
            type="button"
            aria-label="Remover da grade"
            onClick={remove}
            disabled={!droppedHead}
            title="tira o aparelho da célula escolhida (sai do grupo)"
            className="h-7 cursor-pointer rounded border border-danger/60 px-2 text-[9px] font-medium text-danger uppercase disabled:cursor-not-allowed disabled:opacity-40"
          >
            Remover
          </button>
          <span className="text-[9px] text-dim">
            {group.fixtures.length} aparelhos · {droppedHead ? "célula escolhida" : "escolha uma célula"}
          </span>
        </div>

        <div className="mt-2 flex flex-wrap items-end gap-2 border-t border-line pt-2">
          <label className="flex flex-col text-[9px] tracking-[0.06em] text-dim uppercase">
            X
            <input
              type="number"
              min={1}
              max={64}
              value={cols}
              aria-label="Colunas"
              onChange={(event) => setCols(Number(event.target.value))}
              className="h-7 w-14 rounded border border-line bg-control px-1 text-[11px] text-ink"
            />
          </label>
          <label className="flex flex-col text-[9px] tracking-[0.06em] text-dim uppercase">
            Y
            <input
              type="number"
              min={1}
              max={64}
              value={rows}
              aria-label="Linhas"
              onChange={(event) => setRows(Number(event.target.value))}
              className="h-7 w-14 rounded border border-line bg-control px-1 text-[11px] text-ink"
            />
          </label>
          <button
            type="button"
            onClick={apply}
            className="h-7 cursor-pointer rounded bg-edit px-3 text-[10px] font-medium text-app uppercase"
          >
            Aplicar grade
          </button>
          <p className="min-w-0 flex-1 text-[9px] leading-tight text-dim">
            clique seleciona · shift soma · cabeçalho seleciona linha/coluna · célula
            escolhida pode ser removida · arraste troca
          </p>
        </div>
        {error && (
          <p role="alert" className="mt-1 text-[9px] text-danger">
            {error}
          </p>
        )}
      </div>
    </div>
  );
}
