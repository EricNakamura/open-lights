//! Cabeçalho de seção da referência: rótulo uppercase 10px à esquerda e meta
//! (contagem) em mono à direita. `onAdd` mostra um `+` que cria o item da seção.

export function SectionHead({
  label,
  meta,
  onAdd,
}: {
  label: string;
  meta?: string;
  /// Recebe o clique para o `+` abrir um menu ancorado (issue 03).
  onAdd?: (event: React.MouseEvent) => void;
}) {
  return (
    <div className="flex h-3 items-center justify-between">
      <span className="text-[10px] tracking-[0.1em] text-muted uppercase">{label}</span>
      <div className="flex gap-2">
      {meta && <span className="font-mono text-[10px] text-dim">{meta}</span>}
      {onAdd && (
        <button
          type="button"
          onClick={onAdd}
          aria-label={`Adicionar ${label.toLowerCase()}`}
          className="font-mono text-[10px] text-dim hover:text-ink-label"
        >
          +
        </button>
      )}
      </div>
    </div>
  );
}
