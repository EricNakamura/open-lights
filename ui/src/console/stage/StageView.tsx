//! Palco 2D (E8/issue 02): desenha os fixtures no palco (posição do `<Monitor>`
//! ou grid), com halo = cor × dimmer e um vetor curto de Pan/Tilt. Vive dentro
//! do `StagePanel` (PiP) e mede a própria caixa para o `viewBox` — a escala é
//! uniforme, então os círculos não viram elipses.
//!
//! Fonte: o stream `channels.values` (o `ShowScreen` assina os universos com o
//! PiP montado). Com BLIND ligado, mostra o badge **BLIND PREVIEW**.
//!
//! Clique: acerta o aparelho mais próximo (Shift/Cmd/Ctrl soma ou tira); no
//! vazio não mexe na seleção (Cmd/Ctrl limpa); arrastar desenha o marquee.

import { useEffect, useMemo, useRef, useState } from "react";
import type { FixtureInfo } from "../../protocol";

/// Margem interna do palco (px do `viewBox`).
const PAD = 24;
/// Distância (px) que separa um clique de um arraste.
const DRAG_THRESHOLD = 3;

function channelOf(fixture: FixtureInfo, name: string): number | undefined {
  return fixture.attributes?.find((entry) => entry.attribute === name)?.channel;
}

function hasChannel(fixture: FixtureInfo, name: string): boolean {
  return channelOf(fixture, name) !== undefined;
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

/// Cor do halo: RGB (RGBW soma o branco, com clamp); senão CMY convertido
/// (`255 - c`); senão branco. Âmbar/UV caem no branco (follow-up declarado).
function fixtureColor(
  fixture: FixtureInfo,
  universeValues: Record<number, number[]>,
): string {
  const dimmerChannel = hasChannel(fixture, "MasterDimmer") || hasChannel(fixture, "Dimmer");
  const dimmer = dimmerChannel
    ? Math.max(
        readChannel(fixture, universeValues, "MasterDimmer") ?? 0,
        readChannel(fixture, universeValues, "Dimmer") ?? 0,
      )
    : 255;
  let base: [number, number, number];
  if (hasChannel(fixture, "Red") || hasChannel(fixture, "Green") || hasChannel(fixture, "Blue")) {
    const white = readChannel(fixture, universeValues, "White") ?? 0;
    base = [
      Math.min(255, (readChannel(fixture, universeValues, "Red") ?? 0) + white),
      Math.min(255, (readChannel(fixture, universeValues, "Green") ?? 0) + white),
      Math.min(255, (readChannel(fixture, universeValues, "Blue") ?? 0) + white),
    ];
  } else if (
    hasChannel(fixture, "Cyan") ||
    hasChannel(fixture, "Magenta") ||
    hasChannel(fixture, "Yellow")
  ) {
    base = [
      255 - (readChannel(fixture, universeValues, "Cyan") ?? 0),
      255 - (readChannel(fixture, universeValues, "Magenta") ?? 0),
      255 - (readChannel(fixture, universeValues, "Yellow") ?? 0),
    ];
  } else {
    base = [255, 255, 255];
  }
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
  width,
  height,
}: {
  fixtures: FixtureInfo[];
  universeValues: Record<number, number[]>;
  selection: number[];
  onSelect: (ids: number[]) => void;
  blind: boolean;
  /// Tamanho de projeto do PiP; a caixa real medida vence quando existe.
  width: number;
  height: number;
}) {
  const svgRef = useRef<SVGSVGElement>(null);
  const [size, setSize] = useState({ w: width, h: height });
  const [box, setBox] = useState<{ x1: number; y1: number; x2: number; y2: number } | null>(
    null,
  );
  const gesture = useRef<{
    start: { x: number; y: number };
    last: { x: number; y: number };
    moved: boolean;
    additive: boolean;
    clear: boolean;
  } | null>(null);
  const selected = new Set(selection);

  // Mede a caixa real (o `viewBox` acompanha). Sem `ResizeObserver` (jsdom) a
  // medida do mount basta; com ele, redimensionar o PiP re-mede.
  useEffect(() => {
    const element = svgRef.current;
    if (!element) return;
    const measure = () => {
      const rect = element.getBoundingClientRect();
      if (rect.width <= 0 || rect.height <= 0) return;
      setSize((current) =>
        current.w === rect.width && current.h === rect.height
          ? current
          : { w: rect.width, h: rect.height },
      );
    };
    measure();
    if (typeof ResizeObserver === "undefined") return;
    const observer = new ResizeObserver(measure);
    observer.observe(element);
    return () => observer.disconnect();
  }, [width, height]);

  const { w, h } = size;

  const positions = useMemo(() => {
    const hasPositions = fixtures.some(
      (fixture) => fixture.position && (fixture.position[0] !== 0 || fixture.position[1] !== 0),
    );
    const cols = Math.max(1, Math.ceil(Math.sqrt(fixtures.length)));
    const rows = Math.max(1, Math.ceil(fixtures.length / cols));
    return fixtures.map((fixture, index) => {
      if (hasPositions && fixture.position) {
        return {
          x: PAD + (fixture.position[0] / 1000) * (w - PAD * 2),
          y: PAD + (fixture.position[1] / 1000) * (h - PAD * 2),
        };
      }
      const col = index % cols;
      const row = Math.floor(index / cols);
      return {
        x: cols > 1 ? PAD + (col * (w - PAD * 2)) / (cols - 1) : w / 2,
        y: rows > 1 ? PAD + (row * (h - PAD * 2)) / (rows - 1) : h / 2,
      };
    });
  }, [fixtures, w, h]);

  const point = (event: React.PointerEvent) => {
    const rect = svgRef.current?.getBoundingClientRect();
    if (!rect || rect.width === 0 || rect.height === 0) return { x: 0, y: 0 };
    return {
      x: ((event.clientX - rect.left) / rect.width) * w,
      y: ((event.clientY - rect.top) / rect.height) * h,
    };
  };

  /// Aparelho mais próximo dentro do raio de acerto (proporcional ao palco).
  const nearest = (p: { x: number; y: number }): number | null => {
    const radius = Math.min(20, Math.max(6, Math.min(w, h) * 0.075));
    let best: number | null = null;
    let bestDistance = radius;
    fixtures.forEach((fixture, index) => {
      const position = positions[index];
      const distance = Math.hypot(position.x - p.x, position.y - p.y);
      if (distance <= bestDistance) {
        bestDistance = distance;
        best = fixture.id;
      }
    });
    return best;
  };

  const endGesture = () => {
    const current = gesture.current;
    gesture.current = null;
    setBox(null);
    if (!current) return;
    if (!current.moved) {
      const hit = nearest(current.last);
      if (hit !== null) {
        if (current.additive) {
          onSelect(
            selected.has(hit) ? selection.filter((id) => id !== hit) : [...selection, hit],
          );
        } else {
          onSelect([hit]);
        }
      } else if (current.clear) {
        onSelect([]);
      }
      return;
    }
    const left = Math.min(current.start.x, current.last.x);
    const right = Math.max(current.start.x, current.last.x);
    const top = Math.min(current.start.y, current.last.y);
    const bottom = Math.max(current.start.y, current.last.y);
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
    onSelect(current.additive ? [...new Set([...selection, ...ids])] : ids);
  };

  const radius = Math.min(14, Math.max(5, Math.min(w, h) * 0.06));
  const arrow = 14 * Math.min(1.5, Math.max(0.5, Math.min(w, h) / 240));
  const label = Math.min(12, Math.max(8, Math.min(w, h) * 0.05));

  return (
    <div aria-label="Stage View" className="relative h-full w-full">
      {blind && (
        <span className="absolute top-1.5 left-2 z-10 rounded bg-edit px-2 py-0.5 text-[9px] font-medium tracking-[0.08em] text-app uppercase">
          Blind Preview
        </span>
      )}
      <svg
        ref={svgRef}
        viewBox={`0 0 ${w} ${h}`}
        preserveAspectRatio="none"
        className="h-full w-full cursor-crosshair"
        onPointerDown={(event) => {
          // Captura para o gesto continuar fora do svg (jsdom não implementa).
          try {
            event.currentTarget.setPointerCapture(event.pointerId);
          } catch {
            /* sem captura: o gesto ainda funciona dentro do svg */
          }
          const p = point(event);
          gesture.current = {
            start: p,
            last: p,
            moved: false,
            additive: event.shiftKey || event.metaKey || event.ctrlKey,
            clear: event.metaKey || event.ctrlKey,
          };
          setBox({ x1: p.x, y1: p.y, x2: p.x, y2: p.y });
        }}
        onPointerMove={(event) => {
          const current = gesture.current;
          if (!current) return;
          const p = point(event);
          current.last = p;
          if (
            Math.abs(p.x - current.start.x) > DRAG_THRESHOLD ||
            Math.abs(p.y - current.start.y) > DRAG_THRESHOLD
          ) {
            current.moved = true;
          }
          setBox({ x1: current.start.x, y1: current.start.y, x2: p.x, y2: p.y });
        }}
        onPointerUp={endGesture}
        onPointerCancel={() => {
          gesture.current = null;
          setBox(null);
        }}
      >
        <rect
          x={PAD / 2}
          y={PAD / 2}
          width={Math.max(0, w - PAD)}
          height={Math.max(0, h - PAD)}
          rx={8}
          fill="#0b0d10"
          stroke="#2a2f36"
        />
        {fixtures.map((fixture, index) => {
          const position = positions[index];
          const color = fixtureColor(fixture, universeValues);
          const [invertPan, invertTilt, swap] = fixture.invert ?? [false, false, false];
          let pan = readChannel(fixture, universeValues, "Pan");
          let tilt = readChannel(fixture, universeValues, "Tilt");
          if (swap) [pan, tilt] = [tilt, pan];
          const dx =
            pan === undefined ? 0 : ((pan - 127.5) / 127.5) * arrow * (invertPan ? -1 : 1);
          const dy =
            tilt === undefined ? 0 : ((tilt - 127.5) / 127.5) * arrow * (invertTilt ? -1 : 1);
          const isSelected = selected.has(fixture.id);
          return (
            <g key={fixture.id}>
              <circle
                cx={position.x}
                cy={position.y}
                r={radius}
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
                y={position.y + radius + label + 2}
                textAnchor="middle"
                fontSize={label}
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
        {box && (box.x1 !== box.x2 || box.y1 !== box.y2) && (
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
