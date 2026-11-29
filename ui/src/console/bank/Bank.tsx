//! Bancadas do console (referência quadro 01): um fader por **grupo** — o
//! master dimmer da issue 15. Drag → `group.set_master`; FLASH sobe a 100%
//! momentaneamente e restaura no release (ponteiro ou teclado). O grupo com
//! valor staged fica vermelho (quadro 02, issue 33).
//!
//! A altura vem do `ShowScreen` (alça de resize entre a grade e a bancada); o
//! trilho é flexível para a bancada encolher sem cortar os faders.

import { useRef } from "react";
import type { EngineClient, GroupInfo } from "../../protocol";
import { SectionHead } from "../SectionHead";

export function Bank({
  groups,
  altered,
  client,
  height,
}: {
  groups: GroupInfo[];
  /// Ids de grupos com alguma fixture com valor staged no programmer.
  altered: Set<number>;
  client: EngineClient;
  height: number;
}) {
  return (
    <section
      aria-label="Bancadas"
      style={{ height }}
      className="flex shrink-0 flex-col px-4 pt-4 pb-3"
    >
      <SectionHead
        label="BANCADAS · FADERS"
        meta={`${groups.length} ${groups.length === 1 ? "BANCADA" : "BANCADAS"}`}
      />
      {groups.length === 0 ? (
        <p className="mt-3 rounded-md border border-dashed border-track px-3 py-2 text-[10px] text-dim">
          sem bancadas no show
        </p>
      ) : (
        <div className="mt-3 flex min-h-0 flex-1 gap-3 overflow-x-auto pb-1">
          {groups.map((group) => (
            <BankFader key={group.id} group={group} altered={altered.has(group.id)} client={client} />
          ))}
        </div>
      )}
    </section>
  );
}

function BankFader({
  group,
  altered,
  client,
}: {
  group: GroupInfo;
  altered: boolean;
  client: EngineClient;
}) {
  const previous = useRef(group.master);
  const percent = Math.round((group.master / 255) * 100);
  const dim = group.master === 0;
  const set = (value: number) =>
    client.send({ cmd: "group.set_master", id: group.id, value });

  const flashOn = () => {
    previous.current = group.master;
    set(255);
  };
  const flashOff = () => set(previous.current);

  return (
    <div
      data-altered={altered}
      className="flex h-full w-[181px] shrink-0 flex-col gap-2 pb-1"
    >
      <div
        className={`truncate text-[10px] tracking-[0.06em] uppercase ${
          altered ? "text-danger" : dim ? "text-dim" : "text-ink"
        }`}
      >
        {group.name || `Grupo ${group.id}`}
      </div>
      <div
        className={`text-center font-mono text-[11px] ${
          altered ? "text-danger" : dim ? "text-dim" : "text-accent"
        }`}
      >
        {percent}%
      </div>
      <div className="relative mx-auto min-h-[40px] w-7 flex-1">
        <div className="absolute inset-y-0 left-1/2 w-1.5 -translate-x-1/2 rounded-full border border-line bg-field" />
        <div
          className={`absolute bottom-0 left-1/2 w-1.5 -translate-x-1/2 rounded-full ${
            altered ? "bg-danger" : "bg-accent"
          }`}
          style={{ height: `${percent}%` }}
        />
        <div
          className={`absolute left-1/2 h-4 w-[26px] -translate-x-1/2 rounded-[3px] border ${
            altered ? "border-danger bg-danger" : "border-app bg-ink"
          }`}
          style={{ bottom: `calc(${percent}% - 8px)` }}
        />
        <input
          type="range"
          min={0}
          max={255}
          value={group.master}
          aria-label={`${group.name || `Grupo ${group.id}`} nível`}
          onChange={(event) => set(Number(event.target.value))}
          style={{ writingMode: "vertical-lr", direction: "rtl" }}
          className="absolute inset-0 h-full w-full cursor-pointer opacity-0"
        />
      </div>
      <button
        onPointerDown={flashOn}
        onPointerUp={flashOff}
        onPointerCancel={flashOff}
        onPointerLeave={flashOff}
        onKeyDown={(event) => {
          if (event.key === "Enter" || event.key === " ") {
            event.preventDefault();
            flashOn();
          }
        }}
        onKeyUp={(event) => {
          if (event.key === "Enter" || event.key === " ") flashOff();
        }}
        className={`h-[30px] w-full rounded-md border text-[9px] tracking-[0.1em] uppercase ${
          dim
            ? "border-track bg-transparent text-dim"
            : "border-line bg-control text-ink-label hover:border-hover"
        }`}
      >
        Flash
      </button>
    </div>
  );
}