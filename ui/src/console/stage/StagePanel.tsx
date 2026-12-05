//! Palco 2D como PiP (issue 02): moldura flutuante sobre a grade, com cabeçalho
//! arrastável, tamanhos P/M/G e fechar. O `ShowScreen` guarda aberto/tamanho/
//! posição **por modo** e assina os universos só com o PiP montado.
//!
//! O arraste trabalha em `right`/`bottom` (a caixa cresce para cima e para a
//! esquerda): `bottom = start.bottom - dy`. Com `+dy` o movimento vertical
//! ficaria invertido. Sem host medível (jsdom), o clamp é pulado.

import { useRef } from "react";
import type { FixtureInfo } from "../../protocol";
import { StageView } from "./StageView";

export const STAGE_SIZES = {
  strip: { width: 360, height: 112 },
  medium: { width: 520, height: 200 },
  large: { width: 760, height: 300 },
} as const;
export type StageSize = keyof typeof STAGE_SIZES;
export const STAGE_HEADER = 22;
export const STAGE_MARGIN = 12;

export interface StagePosition {
  right: number;
  bottom: number;
}

const SIZE_ORDER: StageSize[] = ["strip", "medium", "large"];
const SIZE_LABEL: Record<StageSize, string> = { strip: "P", medium: "M", large: "G" };
const SIZE_TITLE: Record<StageSize, string> = {
  strip: "Palco compacto",
  medium: "Palco médio",
  large: "Palco grande",
};

export function StagePanel({
  fixtures,
  universeValues,
  selection,
  onSelect,
  blind,
  size,
  position,
  onSize,
  onPosition,
  onPositionCommit,
  onClose,
}: {
  fixtures: FixtureInfo[];
  universeValues: Record<number, number[]>;
  selection: number[];
  onSelect: (ids: number[]) => void;
  blind: boolean;
  size: StageSize;
  position: StagePosition;
  onSize: (size: StageSize) => void;
  onPosition: (position: StagePosition) => void;
  onPositionCommit: (position: StagePosition) => void;
  onClose: () => void;
}) {
  const panelRef = useRef<HTMLDivElement>(null);
  const drag = useRef<{
    x: number;
    y: number;
    right: number;
    bottom: number;
    last: StagePosition;
  } | null>(null);
  const { width, height } = STAGE_SIZES[size];

  const clamp = (next: StagePosition): StagePosition => {
    const rect = panelRef.current?.parentElement?.getBoundingClientRect();
    if (!rect || rect.width === 0 || rect.height === 0) return next;
    const maxRight = Math.max(STAGE_MARGIN, rect.width - width - STAGE_MARGIN);
    const maxBottom = Math.max(
      STAGE_MARGIN,
      rect.height - height - STAGE_HEADER - STAGE_MARGIN,
    );
    return {
      right: Math.min(Math.max(next.right, STAGE_MARGIN), maxRight),
      bottom: Math.min(Math.max(next.bottom, STAGE_MARGIN), maxBottom),
    };
  };

  return (
    <div
      ref={panelRef}
      aria-label="Palco"
      style={{
        right: position.right,
        bottom: position.bottom,
        width,
        height: height + STAGE_HEADER,
      }}
      className="absolute z-20 flex flex-col overflow-hidden rounded-lg border border-line bg-app shadow-lg"
    >
      <div
        onPointerDown={(event) => {
          // Os botões do cabeçalho não iniciam arraste.
          if ((event.target as HTMLElement).closest("button")) return;
          event.preventDefault();
          try {
            event.currentTarget.setPointerCapture(event.pointerId);
          } catch {
            /* sem captura: o arraste ainda funciona dentro do cabeçalho */
          }
          drag.current = {
            x: event.clientX,
            y: event.clientY,
            right: position.right,
            bottom: position.bottom,
            last: position,
          };
        }}
        onPointerMove={(event) => {
          const current = drag.current;
          if (!current) return;
          const next = clamp({
            right: current.right - (event.clientX - current.x),
            bottom: current.bottom - (event.clientY - current.y),
          });
          current.last = next;
          onPosition(next);
        }}
        onPointerUp={() => {
          const current = drag.current;
          if (!current) return;
          drag.current = null;
          onPositionCommit(current.last);
        }}
        onPointerCancel={() => {
          drag.current = null;
        }}
        className="flex h-[22px] shrink-0 cursor-move items-center gap-1 border-b border-line bg-surface px-2 select-none"
      >
        <span className="text-[9px] tracking-[0.1em] text-dim uppercase">Palco</span>
        <span className="flex-1" />
        {SIZE_ORDER.map((entry) => (
          <button
            key={entry}
            type="button"
            aria-pressed={size === entry}
            title={SIZE_TITLE[entry]}
            onClick={() => onSize(entry)}
            className={`h-[16px] w-[16px] cursor-pointer rounded text-[9px] font-medium ${
              size === entry ? "bg-edit/20 text-edit" : "text-dim hover:text-muted"
            }`}
          >
            {SIZE_LABEL[entry]}
          </button>
        ))}
        <button
          type="button"
          aria-label="Fechar palco"
          title="Fechar palco (tecla V)"
          onClick={onClose}
          className="h-[16px] w-[16px] cursor-pointer rounded text-[9px] text-dim hover:text-muted"
        >
          ✕
        </button>
      </div>
      <div className="min-h-0 flex-1">
        <StageView
          fixtures={fixtures}
          universeValues={universeValues}
          selection={selection}
          onSelect={onSelect}
          blind={blind}
          width={width}
          height={height}
        />
      </div>
    </div>
  );
}
