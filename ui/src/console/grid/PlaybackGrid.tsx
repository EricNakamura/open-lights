//! Grade PLAYBACK do console (referência quadro 01): células = funções do
//! projeto, em ordem. Vazias até 33 slots (3 linhas × 11 colunas), com `+`
//! para criar cena. STORE armado grava o output atual numa célula vazia
//! (`dmxdump.to_scene`); sem STORE, `+` cria cena vazia (`scene.create`).
//!
//! Com uma página de console (issue 12) o slot de cada função vem do `.qxw`;
//! funções sem vínculo preenchem as lacunas **da primeira página** na ordem
//! (páginas seguintes são layout explícito) — nada some ao migrar um show
//! sequencial. Cada célula criada vincula a cena ao slot (page/slot no comando).
//!
//! Páginas (issue 34): navegação ‹/› sobre as páginas do `.qxw`, `+` cria página
//! (`console.add_page`); o menu da célula tem Mover para… (arma o modo — o
//! próximo clique na grade completa a troca de vínculos) e Desvincular
//! (`console.set_cell` com `null`); a célula vazia tem "Vincular função…".
//!
//! O menu da célula é a casa das ações por função (issue 22): carregar no
//! programmer (UPDATE), renomear e apagar — sem `prompt`/`confirm` (não existem
//! no WebView2): renomear é input inline e apagar pede um segundo toque.
//! A definição do menu vive em `../menus/CellMenu.tsx`; o renderer vem da lib
//! `@openlights/context-menu` (issue 29).
//!
//! Edições em lote (issue 15): Ctrl/Cmd+clique alterna a seleção, Shift+clique
//! pega o intervalo; a barra `BatchBar` abre o menu de lote (tempos, valores do
//! programmer, renomear, mover para página, desvincular e apagar). Tudo em cima
//! dos comandos existentes — um pedido por função selecionada.

import type {
  ConsoleFaderInfo,
  ConsolePageInfo,
  ConsoleStoreMode,
  EngineClient,
  FunctionInfo,
  PaletteInfo,
  ProgrammerValue,
  SceneStateEvent,
} from "../../protocol";
import { useEffect, useRef, useState } from "react";
import { useContextMenu, ContextMenu } from "@openlights/context-menu";
import { kindTone, toneColor } from "../../lib/kinds";
import { SectionHead } from "../SectionHead";
import { CellMenu } from "../menus/CellMenu";
import { useConsole } from "../ConsoleContext";
import { displayShortcutKey } from "../shortcuts";
import { BatchBar } from "./BatchBar";
import { consoleSlots } from "./slots";
import { unbindFunctions } from "./unbind";
import { TOTAL } from "./constants";
import { LANES, LANE_SLOTS, lanePages, type ConsoleView } from "./view";
import { FUNCTION_MIME, PALETTE_MIME, dragId, hasDragType, isDragSource } from "./drag";

export function PlaybackGrid({
  functions,
  pages,
  faders,
  running,
  sceneStates,
  storeArmed,
  hasProgrammer,
  programmerValues,
  palettes,
  view,
  onView,
  onStored,
  client,
  onEditMatrix,
  onEditEfx,
}: {
  functions: FunctionInfo[];
  pages: ConsolePageInfo[];
  /// Faders de playback (issue 21: Desvincular limpa célula e fader).
  faders: ConsoleFaderInfo[];
  running: Set<number>;
  sceneStates: Record<number, SceneStateEvent>;
  storeArmed: boolean;
  hasProgrammer: boolean;
  /// Valores staged do programmer (issue 15: "Valores do programmer" em lote).
  programmerValues: ProgrammerValue[];
  /// Paletas do show (issue 03: arrastar para a célula vazia cria a cena).
  palettes: PaletteInfo[];
  /// Visão da grade (issue 07): página única ou faixas (3 páginas).
  view: ConsoleView;
  onView: (view: ConsoleView) => void;
  /// Chamado depois de gravar (issue 31): o Shell desarma o STORE.
  onStored: () => void;
  client: EngineClient;
  onEditMatrix: (id: number) => void;
  onEditEfx: (id: number) => void;
}) {
  const { shortcutMode, assignTarget, setAssignTarget, shortcuts } = useConsole();
  const assigning = shortcutMode === "configure";
  const shortcutByFunction = new Map<number, string>();
  for (const [key, id] of Object.entries(shortcuts)) {
    if (!shortcutByFunction.has(id)) shortcutByFunction.set(id, key);
  }
  const [menu, openMenu, closeMenu] = useContextMenu<{
    fn: FunctionInfo;
    page: number;
    slot: number;
  }>();
  const [emptyMenu, openEmptyMenu, closeEmptyMenu] = useContextMenu<{
    page: number;
    slot: number;
  }>();
  const [laneMenu, openLaneMenu, closeLaneMenu] = useContextMenu<number>();
  const [editing, setEditing] = useState<{ id: number; mode: CellEdit } | null>(null);
  // Páginas (issue 34): navegação local sobre as páginas do `.qxw`.
  const [pageIndex, setPageIndex] = useState(0);
  const safeIndex = Math.min(pageIndex, Math.max(pages.length - 1, 0));
  const page = pages[safeIndex];
  const pageId = page?.id ?? 0;
  // Mover (issue 34): página+slot de origem armados; o próximo clique na grade
  // completa (no modo faixas o destino pode estar em outra página).
  const [moving, setMoving] = useState<{ page: number; slot: number } | null>(null);
  // "Vincular função…": célula esperando a escolha no modal.
  const [binding, setBinding] = useState<{ page: number; slot: number } | null>(null);
  // Seleção múltipla (issue 15): Ctrl/Cmd+clique alterna, Shift+clique pega o
  // intervalo a partir da âncora. Clique simples mantém o disparo/STORE.
  const [selected, setSelected] = useState<Set<number>>(new Set());
  const [anchor, setAnchor] = useState<number | null>(null);
  // Seleção em caixa (issue 15): arrastar o rato desenha um retângulo e
  // seleciona as células ocupadas que ele toca. Ctrl/Cmd/Shift soma à seleção.
  const gridRef = useRef<HTMLDivElement>(null);
  const dragRef = useRef<{
    startX: number;
    startY: number;
    additive: boolean;
    base: Set<number>;
    active: boolean;
    /// O gesto começou numa fonte de arraste (célula): não capturar o ponteiro
    /// nem cancelar o `pointermove`, senão o drag-and-drop nativo não começa.
    dragSource: boolean;
  } | null>(null);
  const suppressClick = useRef(false);
  const [box, setBox] = useState<{
    left: number;
    top: number;
    width: number;
    height: number;
  } | null>(null);
  const [dragging, setDragging] = useState(false);
  const slots = consoleSlots(functions, pages, safeIndex);
  const wantsNewPage = useRef(false);
  // Faixas (issue 07): 3 páginas, uma por linha.
  const lanes = view.mode === "lanes";
  const laneRows = lanePages(view, pages);
  const lanePageIndex = (pageId: number | null) =>
    pageId === null ? -1 : pages.findIndex((entry) => entry.id === pageId);
  const explicitFor = (pageId: number) => {
    const entry = pages.find((candidate) => candidate.id === pageId);
    return new Map((entry?.cells ?? []).map((cell) => [cell.function, cell.slot]));
  };

  // Seleção não sobrevive à troca de página nem a funções apagadas (issue 15).
  useEffect(() => {
    setSelected(new Set());
    setAnchor(null);
  }, [safeIndex]);
  useEffect(() => {
    setSelected((previous) => {
      const ids = new Set(functions.map((fn) => fn.id));
      const next = new Set([...previous].filter((id) => ids.has(id)));
      return next.size === previous.size ? previous : next;
    });
  }, [functions]);

  // Esc limpa a seleção (o modo mover tem o próprio Esc).
  useEffect(() => {
    if (selected.size === 0) return;
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key === "Escape") {
        setSelected(new Set());
        setAnchor(null);
      }
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [selected.size]);

  // Arraste em caixa (issue 15): o retângulo é medido em coordenadas de tela e
  // as células são testadas por interseção do `getBoundingClientRect`. Os
  // handlers ficam no próprio grid com pointer capture (issue 20): soltar o
  // botão fora da janela não deixa o arraste preso.
  const onPointerMove = (event: React.PointerEvent) => {
    const drag = dragRef.current;
    if (!drag) return;
    const dx = event.clientX - drag.startX;
    const dy = event.clientY - drag.startY;
    if (!drag.active && Math.hypot(dx, dy) <= 4) return;
    if (!drag.active) {
      drag.active = true;
      // Captura só quando o arraste começa: capturar no pointerdown faria o
      // `click` da célula mirar a grade (Chrome) e quebraria o disparo da cena.
      // Numa fonte de arraste a captura fica de fora: o gesto pertence ao DnD.
      if (!drag.dragSource) {
        try {
          event.currentTarget.setPointerCapture(event.pointerId);
        } catch {
          /* jsdom não implementa */
        }
      }
    }
    if (!drag.dragSource) event.preventDefault();
    const left = Math.min(drag.startX, event.clientX);
    const top = Math.min(drag.startY, event.clientY);
    const right = Math.max(drag.startX, event.clientX);
    const bottom = Math.max(drag.startY, event.clientY);
    setBox({ left, top, width: right - left, height: bottom - top });
    const ids = new Set<number>();
    for (const element of gridRef.current?.querySelectorAll<HTMLElement>(
      "[data-function-id]",
    ) ?? []) {
      const rect = element.getBoundingClientRect();
      if (
        rect.right >= left &&
        rect.left <= right &&
        rect.bottom >= top &&
        rect.top <= bottom
      ) {
        const id = Number(element.dataset.functionId);
        if (Number.isFinite(id)) ids.add(id);
      }
    }
    setSelected(drag.additive ? new Set([...drag.base, ...ids]) : ids);
  };
  const onPointerUp = (event: React.PointerEvent) => {
    if (!dragRef.current) return;
    if (dragRef.current.active) suppressClick.current = true;
    dragRef.current = null;
    setBox(null);
    setDragging(false);
    try {
      event.currentTarget.releasePointerCapture(event.pointerId);
    } catch {
      /* sem captura */
    }
  };
  const onPointerCancel = () => {
    // Cancelado (ex.: soltou fora da janela): limpa a caixa e não suprime o
    // clique seguinte.
    dragRef.current = null;
    setBox(null);
    setDragging(false);
  };

  // O host reemite console.list depois do add_page; a nova página é a última.
  // No modo faixas ela entra na primeira faixa vazia (ou na última).
  useEffect(() => {
    if (!wantsNewPage.current || pages.length === 0) return;
    wantsNewPage.current = false;
    if (lanes) {
      const rows = [...laneRows];
      const empty = rows.findIndex((id) => id === null);
      rows[empty >= 0 ? empty : LANES - 1] = pages[pages.length - 1].id;
      onView({ ...view, rows });
    } else {
      setPageIndex(pages.length - 1);
    }
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [pages.length]);

  // Esc cancela o modo mover.
  useEffect(() => {
    if (moving === null) return;
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key === "Escape") setMoving(null);
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [moving]);

  const completeMove = (targetPage: number, targetSlot: number) => {
    const source = moving;
    setMoving(null);
    if (!source) return;
    if (source.page === targetPage && source.slot === targetSlot) return;
    const originIndex = lanePageIndex(source.page);
    const targetIndex = lanePageIndex(targetPage);
    if (originIndex < 0 || targetIndex < 0) return;
    const origin = consoleSlots(functions, pages, originIndex)[source.slot];
    if (!origin) return;
    const destination = consoleSlots(functions, pages, targetIndex)[targetSlot];
    client.send({
      cmd: "console.set_cell",
      page: targetPage,
      slot: targetSlot,
      function: origin.id,
    });
    if (destination && explicitFor(targetPage).get(destination.id) === targetSlot) {
      // Troca: a função do destino assume a célula de origem.
      client.send({
        cmd: "console.set_cell",
        page: source.page,
        slot: source.slot,
        function: destination.id,
      });
    } else if (explicitFor(source.page).get(origin.id) === source.slot) {
      // Origem vinculada e destino sem vínculo: solta a origem (o fill reflow).
      client.send({
        cmd: "console.set_cell",
        page: source.page,
        slot: source.slot,
        function: null,
      });
    }
  };

  /// Seleção múltipla (issue 15): Ctrl/Cmd alterna; Shift pega o intervalo de
  /// células ocupadas entre a âncora e o clique.
  const selectCell = (event: React.MouseEvent, slot: number, fn: FunctionInfo) => {
    const additive = event.metaKey || event.ctrlKey;
    // Faixas (issue 07): o slot é por página, então o intervalo não faz sentido
    // entre linhas — Shift vira soma simples.
    const range = event.shiftKey && !lanes;
    setSelected((previous) => {
      // Shift soma o intervalo à seleção (dois intervalos coexistem).
      const next = new Set(previous);
      if (range && anchor !== null) {
        const [from, to] = anchor <= slot ? [anchor, slot] : [slot, anchor];
        for (let index = from; index <= to; index++) {
          const cell = slots[index];
          if (cell) next.add(cell.id);
        }
      } else if (additive && next.has(fn.id)) {
        next.delete(fn.id);
      } else {
        next.add(fn.id);
      }
      return next;
    });
    setAnchor(slot);
  };

  const selectedFunctions = functions.filter((fn) => selected.has(fn.id));
  const moveArmed = moving !== null;
  const laneIndexes = laneRows.map(lanePageIndex).filter((index) => index >= 0);
  const laneCanPrev = laneIndexes.some((index) => index > 0);
  const laneCanNext = laneIndexes.some((index) => index < pages.length - 1);
  const shiftLanes = (delta: number) => {
    const rows = laneRows.map((pageId) => {
      const index = lanePageIndex(pageId);
      if (index < 0) return null;
      const next = Math.min(Math.max(index + delta, 0), pages.length - 1);
      return pages[next]?.id ?? null;
    });
    onView({ ...view, rows });
  };
  const setLane = (row: number, pageId: number | null) => {
    const rows = [...laneRows];
    rows[row] = pageId;
    onView({ ...view, rows });
  };

  /// Inicia o arraste em caixa (issue 15). Modos de tecla/mover usam o clique;
  /// inputs (renomear/nomear) ficam de fora para não roubar a seleção de texto.
  const startBox = (event: React.PointerEvent) => {
    if (event.button !== 0 || assigning || moveArmed) return;
    if ((event.target as HTMLElement).closest("input, textarea, select")) return;
    // Cabeçalho de faixa (issue 07): o clique é do menu, não da caixa.
    if ((event.target as HTMLElement).closest("[data-no-marquee]")) return;
    dragRef.current = {
      startX: event.clientX,
      startY: event.clientY,
      additive: event.metaKey || event.ctrlKey || event.shiftKey,
      base: new Set(selected),
      active: false,
      // Célula arrastável (E1/issue 03): o gesto também pode virar drag-and-drop
      // nativo; a caixa não pode capturar o ponteiro nem cancelar o movimento.
      dragSource: isDragSource(event.target),
    };
    suppressClick.current = false;
    setDragging(true);
  };

  /// Célula da grade (página única ou faixa): o `page` é o da linha, então
  /// STORE/mover/vincular gravam na página certa (issue 07).
  const renderCell = (fn: FunctionInfo | undefined, slot: number, cellPage: number) =>
    fn ? (
      <SceneCell
        key={fn.id}
        index={slot}
        fn={fn}
        running={running.has(fn.id)}
        fadeIn={fn.kind === "Scene" ? sceneStates[fn.id]?.fade_in : undefined}
        page={cellPage}
        storeArmed={storeArmed}
        hasProgrammer={hasProgrammer}
        onStored={onStored}
        client={client}
        moveArmed={moveArmed}
        onMoveTo={completeMove}
        assigning={assigning}
        assigned={assignTarget === fn.id}
        selected={selected.has(fn.id)}
        shortcut={shortcutByFunction.get(fn.id)}
        onAssign={() => setAssignTarget(fn.id)}
        onSelect={(event) => selectCell(event, slot, fn)}
        editing={editing?.id === fn.id ? editing.mode : null}
        onEdit={(mode) => setEditing(mode ? { id: fn.id, mode } : null)}
        onContext={(event) => openMenu(event, { fn, page: cellPage, slot })}
      />
    ) : (
      <EmptyCell
        key={`empty-${slot}`}
        index={slot}
        page={cellPage}
        storeArmed={storeArmed}
        hasProgrammer={hasProgrammer}
        palettes={palettes}
        onStored={onStored}
        client={client}
        moveArmed={moveArmed}
        onMoveTo={completeMove}
        assigning={assigning}
        onContext={(event) => openEmptyMenu(event, { page: cellPage, slot })}
      />
    );

  return (
    <div className="flex min-h-0 flex-col px-4 pt-4">
      <div className="flex items-center gap-3">
        <div className="min-w-0 flex-1">
          <SectionHead
            label={
              lanes
                ? "PLAYBACK · FAIXAS"
                : `PLAYBACK · ${
                    page?.name ? page.name.toUpperCase() : `PÁGINA ${(page?.id ?? 0) + 1}`
                  }`
            }
            meta={
              assigning
                ? "TECLAS: CLIQUE NA CENA E PRESSIONE A TECLA · ESC CANCELA"
                : moveArmed
                  ? "MOVER: CLIQUE NO DESTINO · ESC CANCELA"
                  : `${Math.min(functions.filter((fn) => fn.kind === "Scene").length, TOTAL)}/${TOTAL} CENAS`
            }
          />
        </div>
        <div className="flex items-center gap-[3px] rounded-lg border border-line bg-field p-[3px]">
          <ViewPill active={!lanes} onClick={() => onView({ ...view, mode: "page" })}>
            Páginas
          </ViewPill>
          <ViewPill active={lanes} onClick={() => onView({ ...view, mode: "lanes" })}>
            Faixas
          </ViewPill>
        </div>
        <button
          type="button"
          aria-label="Página anterior"
          disabled={lanes ? !laneCanPrev : safeIndex === 0}
          onClick={() => (lanes ? shiftLanes(-1) : setPageIndex(safeIndex - 1))}
          className="cursor-pointer font-mono text-[10px] text-dim hover:text-ink-label disabled:cursor-not-allowed disabled:opacity-40"
        >
          ‹
        </button>
        <button
          type="button"
          aria-label="Próxima página"
          disabled={lanes ? !laneCanNext : safeIndex >= pages.length - 1}
          onClick={() => (lanes ? shiftLanes(1) : setPageIndex(safeIndex + 1))}
          className="cursor-pointer font-mono text-[10px] text-dim hover:text-ink-label disabled:cursor-not-allowed disabled:opacity-40"
        >
          ›
        </button>
        <button
          type="button"
          aria-label="Nova página"
          title="Criar página de playback"
          onClick={() => {
            wantsNewPage.current = true;
            client.send({ cmd: "console.add_page" });
          }}
          className="cursor-pointer font-mono text-[10px] text-dim hover:text-ink-label"
        >
          +
        </button>
      </div>
      <div
        ref={gridRef}
        onPointerDown={startBox}
        onPointerMove={onPointerMove}
        onPointerUp={onPointerUp}
        onPointerCancel={onPointerCancel}
        onDragStart={() => {
          // Um drag nativo começou (célula → fader): a caixa não pode ficar
          // presa nem suprimir o clique seguinte.
          dragRef.current = null;
          setBox(null);
          setDragging(false);
        }}
        onClickCapture={(event) => {
          // Um arraste em caixa não pode disparar o clique da célula.
          if (!suppressClick.current) return;
          suppressClick.current = false;
          event.preventDefault();
          event.stopPropagation();
        }}
        className={`mt-3 ${dragging ? "select-none" : ""}`}
      >
        {lanes ? (
          <div className="flex flex-col gap-3">
            {laneRows.map((pageId, row) => {
              const index = lanePageIndex(pageId);
              const lanePage = index >= 0 ? pages[index] : undefined;
              const laneSlots = lanePage
                ? consoleSlots(functions, pages, index).slice(0, LANE_SLOTS)
                : [];
              return (
                <section
                  key={row}
                  aria-label={`Faixa ${row + 1}`}
                  className="flex flex-col gap-1"
                >
                  <div data-no-marquee className="flex items-center gap-2">
                    <span className="text-[9px] tracking-[0.1em] text-dim uppercase">
                      Faixa {row + 1}
                    </span>
                    <button
                      type="button"
                      aria-label={`Página da faixa ${row + 1}`}
                      onClick={(event) => openLaneMenu(event, row)}
                      className="h-5 cursor-pointer rounded border border-line bg-control px-1.5 text-[9px] tracking-[0.06em] text-ink-label uppercase hover:border-hover"
                    >
                      {lanePage ? lanePage.name || `Página ${lanePage.id + 1}` : "sem página"} ▾
                    </button>
                  </div>
                  {lanePage ? (
                    <div className="grid grid-cols-11 items-start gap-x-[7.6px] gap-4">
                      {laneSlots.map((fn, slot) => renderCell(fn, slot, lanePage.id))}
                    </div>
                  ) : (
                    <p className="rounded-lg border border-dashed border-track px-3 py-2 text-[10px] text-dim">
                      sem página — escolha uma no menu da faixa
                    </p>
                  )}
                </section>
              );
            })}
          </div>
        ) : (
          <div className="grid grid-cols-11 items-start gap-x-[7.6px] gap-4">
            {slots.map((fn, index) => renderCell(fn, index, pageId))}
          </div>
        )}
      </div>
      {/* Depois da grade (issue 22): aparecer/sumir não desloca as células. */}
      {selectedFunctions.length > 0 && (
        <BatchBar
          selected={selectedFunctions}
          functions={functions}
          pages={pages}
          faders={faders}
          currentPage={lanes ? (laneRows.find((id) => id !== null) ?? pageId) : pageId}
          programmerValues={programmerValues}
          client={client}
          onClear={() => {
            setSelected(new Set());
            setAnchor(null);
          }}
        />
      )}
      {box && (
        <div
          aria-hidden
          className="pointer-events-none fixed z-40 border border-select bg-select/10"
          style={{ left: box.left, top: box.top, width: box.width, height: box.height }}
        />
      )}
      {menu && (
        <CellMenu
          x={menu.point.x}
          y={menu.point.y}
          fn={menu.payload.fn}
          client={client}
          onEditMatrix={() => onEditMatrix(menu.payload.fn.id)}
          onEditEfx={() => onEditEfx(menu.payload.fn.id)}
          onRename={() => setEditing({ id: menu.payload.fn.id, mode: "rename" })}
          onDelete={() => setEditing({ id: menu.payload.fn.id, mode: "delete" })}
          onMove={() => setMoving({ page: menu.payload.page, slot: menu.payload.slot })}
          onUnbind={
            explicitFor(menu.payload.page).get(menu.payload.fn.id) === menu.payload.slot
              ? () => unbindFunctions([menu.payload.fn], pages, client, { faders })
              : undefined
          }
          onClose={closeMenu}
        />
      )}
      {emptyMenu && (
        <ContextMenu
          x={emptyMenu.point.x}
          y={emptyMenu.point.y}
          label={`Célula ${emptyMenu.payload.slot + 1}`}
          items={[
            {
              label: "Vincular função…",
              onSelect: () => setBinding(emptyMenu.payload),
            },
          ]}
          onClose={closeEmptyMenu}
        />
      )}
      {laneMenu && (
        <ContextMenu
          x={laneMenu.point.x}
          y={laneMenu.point.y}
          label={`Página da faixa ${laneMenu.payload + 1}`}
          items={[
            ...pages.map((entry) => ({
              label: entry.name || `Página ${entry.id + 1}`,
              onSelect: () => setLane(laneMenu.payload, entry.id),
            })),
            { label: "Sem página", onSelect: () => setLane(laneMenu.payload, null) },
          ]}
          onClose={closeLaneMenu}
        />
      )}
      {binding !== null && (
        <BindFunctionModal
          slot={binding.slot}
          functions={functions}
          onPick={(id) => {
            client.send({
              cmd: "console.set_cell",
              page: binding.page,
              slot: binding.slot,
              function: id,
            });
            setBinding(null);
          }}
          onClose={() => setBinding(null)}
        />
      )}
    </div>
  );
}

/// Pílula do seletor Páginas/Faixas (issue 07).
function ViewPill({
  active,
  onClick,
  children,
}: {
  active: boolean;
  onClick: () => void;
  children: React.ReactNode;
}) {
  return (
    <button
      type="button"
      aria-pressed={active}
      onClick={onClick}
      className={`h-[22px] cursor-pointer rounded-md px-2.5 text-[9px] font-medium tracking-[0.06em] uppercase ${
        active ? "bg-track text-ink" : "text-dim hover:text-muted"
      }`}
    >
      {children}
    </button>
  );
}

type CellEdit = "rename" | "delete";

function SceneCell({
  index,
  fn,
  running,
  fadeIn,
  page,
  storeArmed,
  hasProgrammer,
  onStored,
  client,
  moveArmed,
  onMoveTo,
  assigning,
  assigned,
  selected,
  shortcut,
  onAssign,
  onSelect,
  editing,
  onEdit,
  onContext,
}: {
  index: number;
  fn: FunctionInfo;
  running: boolean;
  fadeIn?: number;
  page: number;
  storeArmed: boolean;
  hasProgrammer: boolean;
  onStored: () => void;
  client: EngineClient;
  moveArmed: boolean;
  onMoveTo: (page: number, slot: number) => void;
  assigning: boolean;
  assigned: boolean;
  selected: boolean;
  shortcut?: string;
  onAssign: () => void;
  onSelect: (event: React.MouseEvent) => void;
  editing: CellEdit | null;
  onEdit: (mode: CellEdit | null) => void;
  onContext: (event: React.MouseEvent) => void;
}) {
  const tone = kindTone(fn.kind);
  const color = toneColor(tone);
  // Seleção em amarelo (issue 15): borda + tint + barra interna, sem `outline`
  // (não mexe no layout do grid).
  const accent = selected ? "var(--color-select)" : color;
  const number = String(index + 1).padStart(2, "0");
  // STORE armado sobre uma cena/Collection ocupada reescreve o vínculo (issue 13)
  // e, com efeito inline, a célula passa a apontar para a Collection (issue 12).
  const storeIntoCell =
    storeArmed && hasProgrammer && (fn.kind === "Scene" || fn.kind === "Collection");
  const [storeConfirm, setStoreConfirm] = useState(false);
  const store = (mode: ConsoleStoreMode) => {
    client.send({ cmd: "programmer.store", name: fn.name, page, slot: index, mode });
    setStoreConfirm(false);
    onStored();
  };

  if (editing === "rename") {
    return <RenameForm fn={fn} client={client} onClose={() => onEdit(null)} />;
  }
  if (editing === "delete") {
    return <DeleteConfirm fn={fn} client={client} onClose={() => onEdit(null)} />;
  }
  if (storeConfirm) {
    return (
      <div
        role="dialog"
        aria-label={`Gravar na célula ${number}`}
        className="flex h-20 w-full flex-col justify-center gap-1 rounded-lg border border-edit bg-field p-1.5"
      >
        <span className="text-[9px] tracking-[0.08em] text-edit uppercase">
          Célula {number} ocupada
        </span>
        <button
          type="button"
          autoFocus
          onClick={() => store("merge")}
          className="h-6 cursor-pointer rounded bg-edit text-[9px] font-medium tracking-[0.08em] text-app uppercase"
        >
          Merge
        </button>
        <div className="flex gap-1">
          <button
            type="button"
            onClick={() => store("overwrite")}
            className="h-6 flex-1 cursor-pointer rounded border border-danger/60 text-[9px] font-medium tracking-[0.08em] text-danger uppercase hover:bg-danger/10"
          >
            Overwrite
          </button>
          <button
            type="button"
            aria-label="Cancelar STORE"
            onClick={() => setStoreConfirm(false)}
            className="h-6 w-6 cursor-pointer rounded border border-line text-[9px] text-dim hover:border-hover"
          >
            ✕
          </button>
        </div>
      </div>
    );
  }
  return (
    <button
      data-tone={tone}
      data-kind={fn.kind}
      data-running={running}
      data-selected={selected}
      data-function-id={fn.id}
      draggable
      onDragStart={(event) => {
        // E1: arrastar a célula para um fader da bancada vincula direto.
        event.dataTransfer.setData(FUNCTION_MIME, String(fn.id));
        event.dataTransfer.effectAllowed = "copy";
      }}
      aria-pressed={selected}
      aria-label={`${fn.kind === "Scene" ? "Cena" : "Função"} ${number} ${fn.name}`}
      title={
        assigning
          ? `${fn.name} · clique e pressione a tecla`
          : `${fn.name} · ${fn.kind} · ${storeIntoCell ? "STORE" : running ? "rodando" : "parada"} · Ctrl/Cmd+clique seleciona · clique direito/Shift+F10 para ações`
      }
      onContextMenu={onContext}
      onKeyDown={(event) => {
        // Seleção por teclado (issue 23): Ctrl/Cmd+Espaço alterna a célula
        // focada sem disparar a cena.
        if ((event.metaKey || event.ctrlKey) && event.key === " ") {
          event.preventDefault();
          onSelect({ metaKey: true, ctrlKey: false, shiftKey: false } as React.MouseEvent);
          return;
        }
        // Teclado: Shift+F10 ou a tecla de menu abre as ações (item 7, issue 38).
        if (event.key === "ContextMenu" || (event.shiftKey && event.key === "F10")) {
          event.preventDefault();
          const rect = event.currentTarget.getBoundingClientRect();
          // O renderer só lê clientX/clientY; ancore no canto da célula.
          onContext({
            clientX: rect.left + 8,
            clientY: rect.bottom,
            preventDefault: () => {},
          } as React.MouseEvent);
        }
      }}
      onClick={(event) => {
        // Seleção múltipla (issue 15): Ctrl/Cmd alterna, Shift pega o intervalo.
        if (event.metaKey || event.ctrlKey || event.shiftKey) {
          onSelect(event);
          return;
        }
        // Configurando teclas: o clique só escolhe a célula (não dispara).
        if (assigning) {
          onAssign();
          return;
        }
        // Mover armado (issue 34): o clique completa a troca de vínculos.
        if (moveArmed) {
          onMoveTo(page, index);
          return;
        }
        // Com STORE armado o clique não liga a função (issue 31): grava quando
        // há programmer para gravar (Merge/Overwrite, issue 11/12), senão é no-op.
        if (storeArmed) {
          if (storeIntoCell) setStoreConfirm(true);
          return;
        }
        client.send({
          cmd: "function.set_status",
          id: fn.id,
          status: running ? "stopped" : "running",
        });
      }}
      style={{
        borderColor: accent,
        backgroundColor: selected
          ? "color-mix(in srgb, var(--color-select) 16%, transparent)"
          : `color-mix(in srgb, ${color} ${running ? "20%" : "10%"}, transparent)`,
        boxShadow: selected ? "inset 3px 0 0 var(--color-select)" : undefined,
      }}
      className={`flex h-20 w-full flex-col justify-between rounded-lg border p-1.5 text-left ${
        assigning
          ? "cursor-crosshair hover:outline hover:outline-edit"
          : moveArmed
            ? "cursor-crosshair hover:outline hover:outline-accent"
            : ""
      } ${assigned ? "outline outline-edit" : ""}`}
    >
      <span className="flex items-center justify-between gap-1">
        <span
          title="Arraste a célula para um fader da bancada"
          className="cursor-grab font-mono text-[9px]"
          style={{ color: accent }}
        >
          {number}
        </span>
        {shortcut && (
          <span
            data-shortcut={displayShortcutKey(shortcut)}
            title="Atalho de teclado"
            className="rounded bg-track px-1 font-mono text-[8px] text-ink-label"
          >
            {displayShortcutKey(shortcut)}
          </span>
        )}
      </span>
      <span className="flex min-h-0 min-w-0 flex-1 flex-col justify-center gap-0.5">
        <span className="line-clamp-3 break-words text-[11px] font-semibold leading-[1.12] text-ink uppercase">
          {fn.name}
        </span>
        {fadeIn !== undefined && (
          <span className="block font-mono text-[9px]" style={{ color: accent }}>
            {(fadeIn / 1000).toFixed(1)}s
          </span>
        )}
      </span>
    </button>
  );
}

/// Renomear inline (issue 22): o WebView2 não tem `prompt`; o input entra na
/// própria célula, como a nomeação das células vazias.
function RenameForm({
  fn,
  client,
  onClose,
}: {
  fn: FunctionInfo;
  client: EngineClient;
  onClose: () => void;
}) {
  const [name, setName] = useState(fn.name);
  return (
    <form
      onSubmit={(event) => {
        event.preventDefault();
        const trimmed = name.trim();
        if (!trimmed) return;
        client.send({ cmd: "function.rename", id: fn.id, name: trimmed });
        onClose();
      }}
      aria-label={`Renomear ${fn.name}`}
      className="flex h-20 w-full flex-col justify-between rounded-lg border border-edit bg-field p-1.5"
    >
      <input
        autoFocus
        value={name}
        aria-label="Nome da função"
        onChange={(event) => setName(event.target.value)}
        onKeyDown={(event) => {
          if (event.key === "Escape") onClose();
        }}
        className="w-full rounded border border-line bg-control px-1 py-0.5 text-[10px] text-ink"
      />
      <div className="flex gap-1">
        <button
          type="submit"
          className="h-5 flex-1 rounded bg-edit text-[9px] font-medium text-app uppercase"
        >
          Renomear
        </button>
        <button
          type="button"
          aria-label="Cancelar"
          onClick={onClose}
          className="h-5 w-6 rounded border border-line bg-control text-[9px] text-dim"
        >
          ✕
        </button>
      </div>
    </form>
  );
}

/// Apagar com confirmação em dois toques (issue 22) — sem `confirm` do
/// WebView2; substitui o apagar direto dos editores clássicos.
function DeleteConfirm({
  fn,
  client,
  onClose,
}: {
  fn: FunctionInfo;
  client: EngineClient;
  onClose: () => void;
}) {
  return (
    <div
      aria-label={`Apagar ${fn.name}`}
      className="flex h-20 w-full flex-col justify-between rounded-lg border border-danger bg-field p-1.5"
    >
      <span className="min-w-0 truncate text-[10px] text-danger">
        apagar «{fn.name}»?
      </span>
      <div className="flex gap-1">
        <button
          type="button"
          onClick={() => {
            client.send({ cmd: "function.delete", id: fn.id });
            onClose();
          }}
          className="h-5 flex-1 rounded bg-danger text-[9px] font-medium text-app uppercase"
        >
          Apagar
        </button>
        <button
          type="button"
          aria-label="Cancelar"
          onClick={onClose}
          className="h-5 w-6 rounded border border-line bg-control text-[9px] text-dim"
        >
          ✕
        </button>
      </div>
    </div>
  );
}

function EmptyCell({
  index,
  page,
  storeArmed,
  hasProgrammer,
  palettes,
  onStored,
  client,
  moveArmed,
  onMoveTo,
  assigning,
  onContext,
}: {
  index: number;
  page: number;
  storeArmed: boolean;
  hasProgrammer: boolean;
  palettes: PaletteInfo[];
  onStored: () => void;
  client: EngineClient;
  moveArmed: boolean;
  onMoveTo: (page: number, slot: number) => void;
  assigning: boolean;
  onContext: (event: React.MouseEvent) => void;
}) {
  const number = String(index + 1).padStart(2, "0");
  const [naming, setNaming] = useState(false);
  const [name, setName] = useState(`Cena ${number}`);
  const [paletteOver, setPaletteOver] = useState(false);

  // Paleta arrastada do pool (issue 03): aplica no programmer e grava a cena
  // nesta célula. Sem seleção o engine recusa (o toast explica).
  const dropPalette = (event: React.DragEvent) => {
    const id = dragId(event, PALETTE_MIME);
    if (id === null) return;
    event.preventDefault();
    setPaletteOver(false);
    const palette = palettes.find((candidate) => candidate.id === id);
    client.send({ cmd: "programmer.apply_palette", id });
    client.send({
      cmd: "programmer.store",
      name: palette?.name || `Paleta ${id + 1}`,
      page,
      slot: index,
    });
  };

  const submit = () => {
    const trimmed = name.trim();
    if (!trimmed) return;
    // `page`/`slot` vinculam a cena criada a esta célula (issue 12).
    if (storeArmed && hasProgrammer) {
      client.send({ cmd: "programmer.store", name: trimmed, page, slot: index });
      onStored();
    } else if (storeArmed) {
      client.send({
        cmd: "dmxdump.to_scene",
        name: trimmed,
        nonzero_only: true,
        page,
        slot: index,
      });
      onStored();
    } else {
      client.send({ cmd: "scene.create", name: trimmed, page, slot: index });
    }
    setNaming(false);
  };

  if (naming) {
    return (
      <form
        onSubmit={(event) => {
          event.preventDefault();
          submit();
        }}
        aria-label={`Nome da célula ${number}`}
        className="flex h-20 w-full flex-col justify-between rounded-lg border border-edit bg-field p-1.5"
      >
        <input
          autoFocus
          value={name}
          aria-label="Nome da cena"
          onChange={(event) => setName(event.target.value)}
          onKeyDown={(event) => {
            if (event.key === "Escape") setNaming(false);
          }}
          className="w-full rounded border border-line bg-control px-1 py-0.5 text-[10px] text-ink"
        />
        <div className="flex gap-1">
          <button
            type="submit"
            className="h-5 flex-1 rounded bg-edit text-[9px] font-medium text-app uppercase"
          >
            {storeArmed ? "Gravar" : "Criar"}
          </button>
          <button
            type="button"
            aria-label="Cancelar"
            onClick={() => setNaming(false)}
            className="h-5 w-6 rounded border border-line bg-control text-[9px] text-dim"
          >
            ✕
          </button>
        </div>
      </form>
    );
  }

  return (
    <button
      aria-label={`Célula ${number} vazia`}
      title={
        moveArmed
          ? "Mover para cá"
          : storeArmed
            ? "Gravar cena aqui"
            : "Criar cena (ou solte uma paleta)"
      }
      onDragOver={(event) => {
        if (!hasDragType(event, PALETTE_MIME)) return;
        event.preventDefault();
        event.dataTransfer.dropEffect = "copy";
        setPaletteOver(true);
      }}
      onDragLeave={() => setPaletteOver(false)}
      onDrop={dropPalette}
      onContextMenu={onContext}
      onKeyDown={(event) => {
        // Teclado: Shift+F10 ou a tecla de menu abre as ações (item 7, issue 38).
        if (event.key === "ContextMenu" || (event.shiftKey && event.key === "F10")) {
          event.preventDefault();
          const rect = event.currentTarget.getBoundingClientRect();
          // O renderer só lê clientX/clientY; ancore no canto da célula.
          onContext({
            clientX: rect.left + 8,
            clientY: rect.bottom,
            preventDefault: () => {},
          } as React.MouseEvent);
        }
      }}
      onClick={(event) => {
        // Ctrl/Cmd/Shift são da seleção múltipla (issue 18): não abrem a
        // nomeação da célula vazia.
        if (event.metaKey || event.ctrlKey || event.shiftKey) return;
        if (assigning) return;
        if (moveArmed) {
          onMoveTo(page, index);
          return;
        }
        setNaming(true);
      }}
      className={`group flex h-20 w-full items-center justify-center rounded-lg border border-dashed ${
        paletteOver
          ? "border-select bg-select/10"
          : moveArmed
            ? "cursor-crosshair border-accent/60 hover:outline hover:outline-accent"
            : storeArmed
              ? "border-edit/60"
              : "border-track hover:border-hover"
      }`}
    >
      {paletteOver ? (
        <span className="text-[9px] font-medium tracking-[0.08em] text-select uppercase">
          Soltar paleta
        </span>
      ) : storeArmed ? (
        <span className="text-[9px] font-medium tracking-[0.08em] text-edit uppercase">
          Gravar aqui
        </span>
      ) : (
        <span className="text-[18px] text-track opacity-0 transition-opacity group-hover:opacity-100">
          +
        </span>
      )}
    </button>
  );
}

/// "Vincular função…" (issue 34): lista as funções do projeto para vincular à
/// célula vazia (`console.set_cell`). Clique fora/Cancelar fecha sem emitir.
function BindFunctionModal({
  slot,
  functions,
  onPick,
  onClose,
}: {
  slot: number;
  functions: FunctionInfo[];
  onPick: (id: number) => void;
  onClose: () => void;
}) {
  const number = String(slot + 1).padStart(2, "0");
  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center bg-app/70" onClick={onClose}>
      <div
        role="dialog"
        aria-label={`Vincular função à célula ${number}`}
        className="flex max-h-[70vh] w-[420px] flex-col rounded-lg border border-line bg-surface p-3"
        onClick={(event) => event.stopPropagation()}
      >
        <p className="text-[10px] tracking-[0.08em] text-muted uppercase">
          Vincular à célula {number}
        </p>
        <div className="mt-2 min-h-0 flex-1 overflow-y-auto">
          {functions.map((fn) => (
            <button
              key={fn.id}
              type="button"
              onClick={() => onPick(fn.id)}
              className="flex h-8 w-full items-center gap-2 rounded px-2 text-left hover:bg-field"
            >
              <span className="font-mono text-[9px] text-dim">{String(fn.id).padStart(3, "0")}</span>
              <span className="min-w-0 flex-1 truncate text-[11px] text-ink">{fn.name}</span>
              <span className="text-[9px] text-dim uppercase">{fn.kind}</span>
            </button>
          ))}
        </div>
        <button
          type="button"
          aria-label="Cancelar vínculo"
          onClick={onClose}
          className="mt-2 h-7 cursor-pointer rounded border border-line bg-control text-[10px] text-dim"
        >
          Cancelar
        </button>
      </div>
    </div>
  );
}
