//! Mini Stage View 2D (E8): gaveta colapsável no topo do SHOW. Desenha os
//! fixtures no palco (posição do `<Monitor>` ou grid), com halo = cor × dimmer
//! e um vetor curto de Pan/Tilt. Seleção por marquee alimenta o programmer.
//!
//! Fonte: o stream `channels.values` (o `ShowScreen` assina os universos com a
//! gaveta aberta). Com BLIND ligado, mostra o badge **BLIND PREVIEW**.

import { useMemo, useRef, useState } from "react";
import type { FixtureInfo } from "../../protocol";

const W = 1000;
const H = 240;

function channelOf(fixture: FixtureInfo, name: string): number | undefined {
  return fixture.attributes?.find((entry) => entry.attribute === name)?.channel;
}

function readChannel(
  fixture: FixtureInfo,
  universeValues: Record<number, number[]>,
  name: string,
): number | undefined {
  const channel = channelOf(fixture, name);
  if (channel === undefined) return undefined;
  return universeValues[fixture.universe]?.[fixture.address + channel] ?? 0;
}

function fixtureColor(
  fixture: FixtureInfo,
  universeValues: Record<number, number[]>,
): string {
  const dimmerChannel =
    channelOf(fixture, "MasterDimmer") !== undefined || channelOf(fixture, "Dimmer") !== undefined;
  const dimmer = dimmerChannel
    ? Math.max(
        readChannel(fixture, universeValues, "MasterDimmer") ?? 0,
        readChannel(fixture, universeValues, "Dimmer") ?? 0,
      )
    : 255;
  const red = readChannel(fixture, universeValues, "Red") ?? 0;
  const green = readChannel(fixture, universeValues, "Green") ?? 0;
  const blue = readChannel(fixture, universeValues, "Blue") ?? 0;
  const white = readChannel(fixture, universeValues, "White") ?? 0;
  const hasRgb = red + green + blue > 0;
  const base = hasRgb ? [red, green, blue] : [white, white, white];
  const scale = dimmer / 255;
  return `rgb(${Math.round(base[0] * scale)}, ${Math.round(base[1] * scale)}, ${Math.round(
    base[2] * scale,
  )})`;
}

export function StageView({
  fixtures,
  universeValues,
  selection,
  onSelect,
  blind,
  height,
}: {
  fixtures: FixtureInfo[];
  universeValues: Record<number, number[]>;
  selection: number[];
  onSelect: (ids: number[]) => void;
  blind: boolean;
  height: number;
}) {
  const svgRef = useRef<SVGSVGElement>(null);
  const [box, setBox] = useState<{ x1: number; y1: number; x2: number; y2: number } | null>(
    null,
  );
  const selected = new Set(selection);

  const positions = useMemo(() => {
    const hasPositions = fixtures.some(
      (fixture) => fixture.position && (fixture.position[0] !== 0 || fixture.position[1] !== 0),
    );
    const cols = Math.max(1, Math.ceil(Math.sqrt(fixtures.length)));
    const rows = Math.max(1, Math.ceil(fixtures.length / cols));
    return fixtures.map((fixture, index) => {
      if (hasPositions && fixture.position) {
        return {
          x: 40 + (fixture.position[0] / 1000) * (W - 80),
          y: 40 + (fixture.position[1] / 1000) * (H - 80),
        };
      }
      const col = index % cols;
      const row = Math.floor(index / cols);
      return {
        x: 60 + (col * (W - 120)) / Math.max(1, cols - 1),
        y: 50 + (row * (H - 100)) / Math.max(1, rows - 1),
      };
    });
  }, [fixtures]);

  const point = (event: React.PointerEvent) => {
    const rect = svgRef.current?.getBoundingClientRect();
    if (!rect) return { x: 0, y: 0 };
    return {
      x: ((event.clientX - rect.left) / rect.width) * W,
      y: ((event.clientY - rect.top) / rect.height) * H,
    };
  };

  return (
    <div
      aria-label="Stage View"
      style={{ height }}
      className="relative shrink-0 border-b border-line bg-app px-4 py-1"
    >
      {blind && (
        <span className="absolute top-2 left-6 z-10 rounded bg-edit px-2 py-0.5 text-[9px] font-medium tracking-[0.08em] text-app uppercase">
          Blind Preview
        </span>
      )}
      <svg
        ref={svgRef}
        viewBox={`0 0 ${W} ${H}`}
        preserveAspectRatio="none"
        className="h-full w-full cursor-crosshair"
        onPointerDown={(event) => {
          event.currentTarget.setPointerCapture(event.pointerId);
          const { x, y } = point(event);
          setBox({ x1: x, y1: y, x2: x, y2: y });
        }}
        onPointerMove={(event) => {
          if (!box) return;
          const { x, y } = point(event);
          setBox({ ...box, x2: x, y2: y });
        }}
        onPointerUp={() => {
          if (!box) return;
          const left = Math.min(box.x1, box.x2);
          const right = Math.max(box.x1, box.x2);
          const top = Math.min(box.y1, box.y2);
          const bottom = Math.max(box.y1, box.y2);
          const ids = fixtures
            .filter((_, index) => {
              const position = positions[index];
              return (
                position.x >= left &&
                position.x <= right &&
                position.y >= top &&
                position.y <= bottom
              );
            })
            .map((fixture) => fixture.id);
          onSelect(ids);
          setBox(null);
        }}
        onPointerCancel={() => setBox(null)}
      >
        <rect x={20} y={20} width={W - 40} height={H - 40} rx={8} fill="#0b0d10" stroke="#2a2f36" />
        {fixtures.map((fixture, index) => {
          const position = positions[index];
          const color = fixtureColor(fixture, universeValues);
          const pan = readChannel(fixture, universeValues, "Pan");
          const tilt = readChannel(fixture, universeValues, "Tilt");
          const dx = pan === undefined ? 0 : ((pan - 127.5) / 127.5) * 14;
          const dy = tilt === undefined ? 0 : ((tilt - 127.5) / 127.5) * 14;
          const isSelected = selected.has(fixture.id);
          return (
            <g key={fixture.id}>
              <circle
                cx={position.x}
                cy={position.y}
                r={16}
                fill={color}
                stroke={isSelected ? "#ffd400" : "#3a4048"}
                strokeWidth={isSelected ? 3 : 1.5}
                opacity={0.95}
              />
              {(dx !== 0 || dy !== 0) && (
                <line
                  x1={position.x}
                  y1={position.y}
                  x2={position.x + dx}
                  y2={position.y + dy}
                  stroke="#9aa4b2"
                  strokeWidth={2}
                  markerEnd="url(#arrow)"
                />
              )}
              <text
                x={position.x}
                y={position.y + 30}
                textAnchor="middle"
                fontSize={11}
                fill="#9aa4b2"
              >
                {fixture.name}
              </text>
            </g>
          );
        })}
        <defs>
          <marker id="arrow" markerWidth="6" markerHeight="6" refX="3" refY="3" orient="auto">
            <path d="M0,0 L6,3 L0,6 Z" fill="#9aa4b2" />
          </marker>
        </defs>
        {box && (
          <rect
            x={Math.min(box.x1, box.x2)}
            y={Math.min(box.y1, box.y2)}
            width={Math.abs(box.x2 - box.x1)}
            height={Math.abs(box.y2 - box.y1)}
            fill="rgba(255,212,0,0.12)"
            stroke="#ffd400"
            strokeDasharray="4 3"
          />
        )}
      </svg>
    </div>
  );
}
