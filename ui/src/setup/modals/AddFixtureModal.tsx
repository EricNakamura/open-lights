//! Popover ADICIONAR FIXTURE (referência quadro 06): quantidade, grupo de
//! destino e endereço inicial com auto-patch.

import { useState } from "react";
import type { EngineClient, FixtureInfo, GroupInfo, UniversePatchInfo } from "../../protocol";
import { nextFreeAddress } from "../../lib/patch";
import { formatPatch, knownUniverses, parsePatch } from "../format";
import type { AddTarget } from "../Library";
import { Modal } from "./Modal";

function defaultPatch(fixtures: FixtureInfo[], universes: number, channels: number): string {
  for (let universe = 1; universe <= Math.max(1, universes); universe++) {
    const free = nextFreeAddress(fixtures, universe, channels);
    if (free !== null) return formatPatch(universe, free);
  }
  return "";
}

function escapeRegExp(value: string): string {
  return value.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
}

/// `<Modelo> NN` com o próximo número livre (01, 02…).
function nextNames(fixtures: FixtureInfo[], model: string, quantity: number): string[] {
  const prefix = model.trim() || "Fixture";
  const pattern = new RegExp(`^${escapeRegExp(prefix)}\\s+(\\d+)$`, "i");
  let next = 1;
  for (const fixture of fixtures) {
    const match = pattern.exec(fixture.name);
    if (match) next = Math.max(next, Number(match[1]) + 1);
  }
  const used = new Set(fixtures.map((fixture) => fixture.name));
  const names: string[] = [];
  for (let index = 0; index < quantity; index++) {
    let name: string;
    do {
      name = `${prefix} ${String(next++).padStart(2, "0")}`;
    } while (used.has(name));
    used.add(name);
    names.push(name);
  }
  return names;
}

export function AddFixtureModal({
  choice,
  fixtures,
  groups,
  universes,
  patch,
  client,
  onClose,
}: {
  choice: AddTarget;
  /// 1-based, como a tela.
  fixtures: FixtureInfo[];
  groups: GroupInfo[];
  universes: number;
  /// Universos reais do patch (issue 45): valida o endereço digitado.
  patch: UniversePatchInfo[];
  client: EngineClient;
  onClose: () => void;
}) {
  const [quantity, setQuantity] = useState(1);
  const [groupId, setGroupId] = useState(() =>
    String(groups.find((group) => group.name.toLowerCase() === "palco")?.id ?? ""),
  );
  const [address, setAddress] = useState(() =>
    defaultPatch(fixtures, universes, choice.channels),
  );
  const reserved = quantity * choice.channels;
  const parsed = parsePatch(address);
  const valid =
    parsed !== null &&
    choice.manufacturer.trim() !== "" &&
    choice.model.trim() !== "" &&
    choice.mode !== "" &&
    parsed.address + reserved - 1 <= 512 &&
    knownUniverses(patch).has(parsed.universe);

  const add = () => {
    if (!valid || parsed === null) return;
    const names = nextNames(fixtures, choice.model, quantity);
    // O host vincula ao grupo no mesmo pedido (`group?`, issue 41) — sem
    // prever os ids que o engine vai atribuir.
    const group = groups.find((item) => String(item.id) === groupId);
    for (let index = 0; index < quantity; index++) {
      client.send({
        cmd: "fixture.add",
        manufacturer: choice.manufacturer,
        model: choice.model,
        mode: choice.mode,
        universe: parsed.universe - 1,
        address: parsed.address - 1 + index * choice.channels,
        name: names[index],
        ...(group ? { group: group.id } : {}),
      });
    }
    onClose();
  };

  return (
    <Modal
      title="Adicionar fixture"
      width="w-[280px]"
      align="left"
      border="border-edit"
      closeOnOutside={false}
      onClose={onClose}
      footer={
        <>
          <button
            type="button"
            onClick={onClose}
            className="h-8 cursor-pointer rounded-md border border-line px-3 text-[9px] font-medium tracking-[0.08em] text-ink-label uppercase hover:border-hover"
          >
            Cancelar
          </button>
          <button
            type="button"
            disabled={!valid}
            onClick={add}
            className="h-8 cursor-pointer rounded-md bg-edit px-3 text-[9px] font-medium tracking-[0.08em] text-app uppercase disabled:cursor-not-allowed disabled:bg-control disabled:text-dim"
          >
            Adicionar
          </button>
        </>
      }
    >
      <p className="text-[11px] text-ink">
        {choice.model || "Fixture"}{" "}
        <span className="text-dim">· {choice.channels} ch</span>
      </p>

      <div className="mt-4 flex items-center justify-between">
        <span className="text-[9px] tracking-[0.08em] text-muted uppercase">Quantidade</span>
        <div className="flex h-7 items-center overflow-hidden rounded-md border border-line bg-control">
          <button
            type="button"
            aria-label="Diminuir quantidade"
            disabled={quantity <= 1}
            onClick={() => setQuantity((value) => Math.max(1, value - 1))}
            className="h-full cursor-pointer px-2 text-[12px] text-ink-label disabled:cursor-not-allowed disabled:text-dim"
          >
            –
          </button>
          <span className="w-7 text-center font-mono text-[10px] text-ink">{quantity}</span>
          <button
            type="button"
            aria-label="Aumentar quantidade"
            onClick={() => setQuantity((value) => value + 1)}
            className="h-full cursor-pointer px-2 text-[12px] text-ink-label hover:text-ink"
          >
            +
          </button>
        </div>
      </div>

      <div className="mt-3">
        <label className="block text-[9px] tracking-[0.08em] text-muted uppercase" htmlFor="add-group">
          Grupo de destino
        </label>
        <select
          id="add-group"
          aria-label="Grupo de destino"
          value={groupId}
          onChange={(event) => setGroupId(event.target.value)}
          className="mt-1 h-8 w-full rounded-md border border-line bg-field px-2 text-[10px] text-ink-label"
        >
          <option value="">— sem grupo —</option>
          {groups.map((group) => (
            <option key={group.id} value={group.id}>
              {group.name}
            </option>
          ))}
        </select>
      </div>

      <div className="mt-3">
        <label className="block text-[9px] tracking-[0.08em] text-muted uppercase" htmlFor="add-address">
          Endereço inicial (auto-patch)
        </label>
        <input
          id="add-address"
          aria-label="Endereço inicial"
          value={address}
          onChange={(event) => setAddress(event.target.value)}
          placeholder="1.001"
          className="mt-1 h-8 w-full rounded-md border border-line bg-field px-2 font-mono text-[11px] text-ink outline-none placeholder:text-dim"
        />
        <p className="mt-1 text-[9px] text-dim">
          {parsed && !knownUniverses(patch).has(parsed.universe) ? (
            <span className="text-danger">universo {parsed.universe} não existe · crie em + Novo universo</span>
          ) : (
            <>próximo bloco livre · {reserved} {reserved === 1 ? "canal reservado" : "canais reservados"}</>
          )}
        </p>
      </div>
    </Modal>
  );
}