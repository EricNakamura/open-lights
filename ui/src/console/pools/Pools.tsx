//! Pools do console (referência quadro 01): GRUPOS, CORES e POSIÇÕES & EFEITOS.
//! GRUPOS vem do engine (`groups.list`); CORES/POSIÇÕES ficam com estado vazio
//! honesto até a issue 04 (paletas no protocolo).

import type { GroupInfo } from "../../protocol";
import { SectionHead } from "../SectionHead";

export function Pools({
  groups,
  selectedGroups,
  onToggleGroup,
}: {
  groups: GroupInfo[];
  selectedGroups: Set<number>;
  onToggleGroup: (id: number) => void;
}) {
  return (
    <aside className="flex w-[280px] shrink-0 flex-col gap-3 overflow-y-auto border-r border-line bg-surface px-[13px] py-[13px]">
      <section className="flex flex-col gap-2">
        <SectionHead label="GRUPOS" meta={`${groups.length}`} />
        {groups.length === 0 ? (
          <Empty label="sem grupos no show" />
        ) : (
          <div className="grid grid-cols-2 gap-x-1.5 gap-y-2.5">
            {groups.map((group) => {
              const active = selectedGroups.has(group.id);
              return (
                <button
                  key={group.id}
                  onClick={() => onToggleGroup(group.id)}
                  title={`${group.name} · ${group.fixtures.length} aparelhos`}
                  className={`h-8 truncate rounded-md border px-2 text-[10px] tracking-[0.06em] uppercase ${
                    active
                      ? "border-edit bg-edit/20 text-edit"
                      : "border-line bg-control text-ink-label hover:border-hover"
                  }`}
                >
                  {group.name}
                </button>
              );
            })}
          </div>
        )}
      </section>

      <section className="flex flex-col gap-2">
        <SectionHead label="CORES" meta="0" />
        <Empty label="sem paletas no show" />
      </section>

      <section className="flex flex-col gap-2">
        <SectionHead label="POSIÇÕES & EFEITOS" meta="0" />
        <Empty label="sem paletas no show" />
      </section>
    </aside>
  );
}

function Empty({ label }: { label: string }) {
  return (
    <p className="rounded-md border border-dashed border-track px-3 py-2 text-[10px] text-dim">
      {label}
    </p>
  );
}
