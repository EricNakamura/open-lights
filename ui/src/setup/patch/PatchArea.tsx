//! Área de aparelhos patchados: cards agrupados, conflito no topo e o card
//! expandido com o guia/DIP. O primeiro card abre por padrão (quadro 04).

import { useEffect, useRef, useState } from "react";
import type { EngineClient, FixtureDefInfo, GroupInfo } from "../../protocol";
import { cardGroup, type PatchCard, type PatchConflict } from "../../lib/patch";
import { SectionHead } from "../../console/SectionHead";
import { ReplaceFixtureModal } from "../modals/ReplaceFixtureModal";
import { ConflictAlert } from "./ConflictAlert";
import { FixtureCard } from "./FixtureCard";

export function PatchArea({
  cards,
  groups,
  defs,
  conflicts,
  universes,
  onResolve,
  locate,
  client,
}: {
  cards: PatchCard[];
  groups: GroupInfo[];
  defs: FixtureDefInfo[];
  conflicts: PatchConflict[];
  universes: number;
  onResolve: () => void;
  locate: number[];
  client: EngineClient;
}) {
  const [expanded, setExpanded] = useState<string | null>(null);
  const [replacing, setReplacing] = useState<PatchCard | null>(null);
  const initialized = useRef(false);

  useEffect(() => {
    if (initialized.current || cards.length === 0) return;
    initialized.current = true;
    setExpanded(cards[0].key);
  }, [cards]);

  const totalFixtures = cards.reduce((total, card) => total + card.fixtures.length, 0);
  const totalChannels = cards.reduce(
    (total, card) => total + card.fixtures.reduce((sum, fixture) => sum + fixture.channels, 0),
    0,
  );
  const universeMeta = universes <= 1 ? "UNIV 1" : `UNIV 1–${universes}`;
  const conflicted = new Set(conflicts.flatMap((conflict) => [conflict.winnerCard, conflict.loserCard]));

  return (
    <div className="min-h-0 flex-1 overflow-y-auto px-4 pt-4 pb-2">
      <SectionHead
        label="APARELHOS PATCHADOS"
        meta={`${totalFixtures} APARELHOS · ${totalChannels} CANAIS · ${universeMeta}`}
      />

      {conflicts.length > 0 && <ConflictAlert conflicts={conflicts} onResolve={onResolve} />}

      {cards.length === 0 ? (
        <p className="mt-3 rounded-lg border border-dashed border-track px-4 py-6 text-[10px] text-dim">
          nenhum aparelho patchado
        </p>
      ) : (
        <div className="mt-3 flex flex-col gap-2">
          {cards.map((card) => (
            <FixtureCard
              key={card.key}
              card={card}
              group={cardGroup(card, groups)}
              expanded={expanded === card.key}
              conflicted={conflicted.has(card.key)}
              onToggle={() => setExpanded((current) => (current === card.key ? null : card.key))}
              onDip={() => setExpanded(card.key)}
              onReplace={() => setReplacing(card)}
              locate={locate}
              client={client}
            />
          ))}
        </div>
      )}
      {replacing && (
        <ReplaceFixtureModal
          fixtures={replacing.fixtures}
          defs={defs}
          client={client}
          onClose={() => setReplacing(null)}
        />
      )}
    </div>
  );
}