//! Cabeçalho de seção da referência: rótulo uppercase 10px à esquerda e meta
//! (contagem) em mono à direita.

export function SectionHead({ label, meta }: { label: string; meta?: string }) {
  return (
    <div className="flex h-3 items-center justify-between">
      <span className="text-[10px] tracking-[0.1em] text-muted uppercase">{label}</span>
      {meta && <span className="font-mono text-[10px] text-dim">{meta}</span>}
    </div>
  );
}
