//! SETUP › FUNÇÕES: grid das meta-funções do show — cue lists (Chaser) e EFX.
//! Cria cue list/EFX, abre os editores, apaga em dois toques e gera cue lists
//! com Matricks. Cenas e matrizes continuam pelo console (STORE / menu da célula).

import { useEffect, useState, useSyncExternalStore } from "react";
import type { EngineClient, FunctionInfo } from "../../protocol";
import type { AppStore } from "../../store";
import { ChaserEditor } from "../../console/modals/ChaserEditor";
import { EfxEditor } from "../../console/modals/EfxEditor";
import { SectionHead } from "../../console/SectionHead";
import { CueGeneratorModal } from "./CueGeneratorModal";
import { MatrixGallery } from "./MatrixGallery";

type Editor = { kind: "chaser" | "efx"; id: number } | null;
type CardKind = "CUE" | "EFX" | "SEQ";

export function FunctionsView({
  store,
  client,
}: {
  store: AppStore;
  client: EngineClient;
}) {
  const state = useSyncExternalStore(store.subscribe, store.getSnapshot);
  const [editor, setEditor] = useState<Editor>(null);
  const [view, setView] = useState<"functions" | "matrices">("functions");
  const [generatorOpen, setGeneratorOpen] = useState(false);
  const [notice, setNotice] = useState<string | null>(null);
  const [search, setSearch] = useState("");
  const [deleteArmed, setDeleteArmed] = useState<number | null>(null);
  const query = search.trim().toLowerCase();
  const visible = (fn: FunctionInfo) =>
    !query || `${fn.name} ${fn.kind}`.toLowerCase().includes(query);
  const chasers = state.functions.filter((fn) => fn.kind === "Chaser" && visible(fn));
  const sequences = state.functions.filter((fn) => fn.kind === "Sequence" && visible(fn));
  const efx = state.functions.filter((fn) => fn.kind === "EFX" && visible(fn));

  // Cue list criado/gerado: abre o editor e mostra o destino.
  useEffect(() => {
    if (!state.cueGenerated) return;
    const event = state.cueGenerated;
    setEditor({ kind: "chaser", id: event.chaser });
    if (event.bound !== null) {
      setNotice(`«${event.name}» vinculado à célula ${String(event.bound + 1).padStart(2, "0")}.`);
    } else if (event.generated) {
      setNotice(`«${event.name}» gerado; sem célula vinculada.`);
    } else {
      setNotice(`«${event.name}» criado.`);
    }
    store.update((current) => ({ ...current, cueGenerated: null }));
  }, [state.cueGenerated, store]);

  // EFX criado: abre o editor e já puxa a seleção do programmer (issue 04).
  useEffect(() => {
    if (!state.efxCreated) return;
    const created = state.efxCreated;
    setEditor({ kind: "efx", id: created.id });
    setNotice(`«${created.name}» criado.`);
    if (state.programmer.selection.length > 0) {
      client.send({ cmd: "efx.add_selection", id: created.id });
    }
    store.update((current) => ({ ...current, efxCreated: null }));
  }, [state.efxCreated, state.programmer.selection, client, store]);

  const uniqueName = (base: string) => {
    let name = base;
    for (let index = 2; state.functions.some((fn) => fn.name === name); index += 1) {
      name = `${base} ${index}`;
    }
    return name;
  };
  const createCueList = () =>
    client.send({ cmd: "chaser.create", name: uniqueName("Novo cue list") });
  const createEfx = () => client.send({ cmd: "efx.create", name: uniqueName("Novo EFX") });
  const remove = (id: number) => {
    client.send({ cmd: "function.delete", id });
    setDeleteArmed(null);
  };

  return (
    <div className="flex min-h-0 flex-1 flex-col">
      <div className="flex shrink-0 items-center gap-1 border-b border-line px-4 py-2">
        {(
          [
            ["functions", "Funções"],
            ["matrices", "Matrizes"],
          ] as const
        ).map(([key, label]) => (
          <button
            key={key}
            type="button"
            aria-pressed={view === key}
            onClick={() => setView(key)}
            className={`h-7 cursor-pointer rounded px-3 text-[10px] font-medium tracking-[0.08em] uppercase ${
              view === key ? "bg-edit/20 text-edit" : "text-dim hover:text-muted"
            }`}
          >
            {label}
          </button>
        ))}
      </div>
      {view === "matrices" ? (
        <MatrixGallery store={store} client={client} />
      ) : (
        <div className="flex min-h-0 flex-1">
      <div className="flex min-h-0 flex-1 flex-col gap-4 overflow-y-auto p-4">
        <div className="flex flex-wrap items-center gap-2 rounded-lg border border-line bg-surface p-3">
          <input
            type="search"
            aria-label="Buscar função"
            placeholder="Buscar cue list ou EFX…"
            value={search}
            onChange={(event) => setSearch(event.target.value)}
            className="h-8 min-w-[200px] flex-1 rounded border border-line bg-field px-2 text-[11px] text-ink outline-none placeholder:text-dim"
          />
          <button
            type="button"
            onClick={createCueList}
            className="h-8 cursor-pointer rounded border border-line bg-control px-3 text-[9px] font-medium tracking-[0.08em] text-ink-label uppercase hover:border-hover"
          >
            + Cue list
          </button>
          <button
            type="button"
            onClick={createEfx}
            className="h-8 cursor-pointer rounded border border-line bg-control px-3 text-[9px] font-medium tracking-[0.08em] text-ink-label uppercase hover:border-hover"
          >
            + EFX
          </button>
          <button
            type="button"
            onClick={() => setGeneratorOpen(true)}
            className="h-8 cursor-pointer rounded border border-accent/60 bg-accent/10 px-3 text-[9px] font-medium tracking-[0.08em] text-accent uppercase hover:bg-accent/20"
          >
            Gerar com Matricks…
          </button>
        </div>

        {notice && (
          <p className="rounded-md border border-line bg-field px-3 py-2 text-[10px] text-ink-label">
            {notice}
          </p>
        )}

        <section>
          <SectionHead label="CUE LISTS · SEQUENCES" meta={String(chasers.length + sequences.length)} />
          <div className="mt-2 grid gap-2 sm:grid-cols-2 xl:grid-cols-3">
            {chasers.map((fn) => (
              <FunctionCard
                key={fn.id}
                fn={fn}
                kind="CUE"
                detail={
                  state.chaserStates[fn.id]
                    ? `${state.chaserStates[fn.id].steps.length} passos`
                    : "sequência de cenas"
                }
                running={state.running.has(fn.id)}
                editLabel="Editar cue list"
                onEdit={() => setEditor({ kind: "chaser", id: fn.id })}
                armed={deleteArmed === fn.id}
                onArm={() => setDeleteArmed(fn.id)}
                onCancel={() => setDeleteArmed(null)}
                onRemove={() => remove(fn.id)}
              />
            ))}
            {sequences.map((fn) => (
              <FunctionCard
                key={fn.id}
                fn={fn}
                kind="SEQ"
                detail="tipo Sequence do QLC+ (runtime não suportado)"
                running={state.running.has(fn.id)}
                editLabel="Sem editor"
                onEdit={() => {}}
                editDisabled
                armed={deleteArmed === fn.id}
                onArm={() => setDeleteArmed(fn.id)}
                onCancel={() => setDeleteArmed(null)}
                onRemove={() => remove(fn.id)}
              />
            ))}
            {chasers.length === 0 && sequences.length === 0 && (
              <EmptyCard
                text={query ? "nenhum cue list encontrado" : "nenhum cue list no show"}
              />
            )}
          </div>
        </section>

        <section>
          <SectionHead label="EFX" meta={String(efx.length)} />
          <div className="mt-2 grid gap-2 sm:grid-cols-2 xl:grid-cols-3">
            {efx.map((fn) => (
              <FunctionCard
                key={fn.id}
                fn={fn}
                kind="EFX"
                detail={
                  state.efxStates[fn.id]
                    ? `${state.efxStates[fn.id].algorithm} · ${state.efxStates[fn.id].fixtures.length} fixtures`
                    : "efeito de movimento"
                }
                running={state.running.has(fn.id)}
                editLabel="Editar efeito"
                onEdit={() => setEditor({ kind: "efx", id: fn.id })}
                armed={deleteArmed === fn.id}
                onArm={() => setDeleteArmed(fn.id)}
                onCancel={() => setDeleteArmed(null)}
                onRemove={() => remove(fn.id)}
              />
            ))}
            {efx.length === 0 && (
              <EmptyCard text={query ? "nenhum EFX encontrado" : "nenhum EFX no show"} />
            )}
          </div>
        </section>
      </div>
      {/* Editor de EFX = painel lateral (issue 04): a grade continua visível. */}
      {editor?.kind === "efx" && (
        <EfxEditor
          id={editor.id}
          store={store}
          client={client}
          onClose={() => setEditor(null)}
        />
      )}
      {editor?.kind === "chaser" && (
        <ChaserEditor
          id={editor.id}
          store={store}
          client={client}
          onClose={() => setEditor(null)}
        />
      )}
      {generatorOpen && (
        <CueGeneratorModal
          store={store}
          client={client}
          onClose={() => setGeneratorOpen(false)}
        />
      )}
        </div>
      )}
    </div>
  );
}

function FunctionCard({
  fn,
  kind,
  detail,
  running,
  editLabel,
  editDisabled,
  onEdit,
  armed,
  onArm,
  onCancel,
  onRemove,
}: {
  fn: FunctionInfo;
  kind: CardKind;
  detail: string;
  running: boolean;
  editLabel: string;
  editDisabled?: boolean;
  onEdit: () => void;
  armed: boolean;
  onArm: () => void;
  onCancel: () => void;
  onRemove: () => void;
}) {
  const tone =
    kind === "CUE"
      ? "border-accent/50 text-accent"
      : kind === "EFX"
        ? "border-edit/50 text-edit"
        : "border-line text-dim";
  return (
    <article className="flex min-h-[132px] flex-col gap-2 rounded-lg border border-line bg-surface p-3">
      <div className="flex items-center justify-between gap-2">
        <span className={`rounded border px-1.5 py-0.5 font-mono text-[8px] ${tone}`}>
          {kind}
        </span>
        {running && (
          <span className="flex items-center gap-1 text-[8px] tracking-[0.08em] text-accent uppercase">
            <span aria-hidden>●</span> Rodando
          </span>
        )}
      </div>
      <div className="min-w-0">
        <p className="line-clamp-2 text-[13px] font-medium leading-snug text-ink" title={fn.name}>
          {fn.name}
        </p>
        <p className="mt-1 truncate text-[9px] text-dim">
          {fn.kind} · {detail}
        </p>
      </div>
      <div className="mt-auto flex gap-1.5">
        {armed ? (
          <>
            <button
              type="button"
              aria-label={`Confirmar apagar ${fn.name}`}
              onClick={onRemove}
              className="h-7 flex-1 cursor-pointer rounded bg-danger px-2 text-[9px] font-medium tracking-[0.08em] text-app uppercase"
            >
              Confirmar
            </button>
            <button
              type="button"
              aria-label={`Cancelar apagar ${fn.name}`}
              onClick={onCancel}
              className="h-7 w-7 cursor-pointer rounded border border-line bg-control text-[10px] text-dim"
            >
              ✕
            </button>
          </>
        ) : (
          <>
            <button
              type="button"
              disabled={editDisabled}
              onClick={onEdit}
              className="h-7 flex-1 cursor-pointer rounded border border-line bg-control px-2 text-[9px] font-medium tracking-[0.08em] text-ink-label uppercase hover:border-hover disabled:cursor-not-allowed disabled:text-dim"
            >
              {editLabel}
            </button>
            <button
              type="button"
              aria-label={`Apagar ${fn.name}`}
              onClick={onArm}
              className="h-7 cursor-pointer rounded border border-danger/50 px-2 text-[9px] font-medium tracking-[0.08em] text-danger uppercase hover:bg-danger/10"
            >
              Apagar
            </button>
          </>
        )}
      </div>
    </article>
  );
}

function EmptyCard({ text }: { text: string }) {
  return (
    <p className="col-span-full rounded-lg border border-dashed border-track px-3 py-4 text-center text-[10px] text-dim">
      {text}
    </p>
  );
}
