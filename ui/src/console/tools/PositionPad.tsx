//! Pad de posicionamento Pan/Tilt em graus — **ferramenta guardada**, não
//! montada no console (decisão de 29/nov/2026: o programmer usa a página de
//! atributos Position, em graus, e o pad fica como ferramenta avulsa).
//!
//! Para usar, monte `<PositionPad pan={...} tilt={...} maxPan={360} maxTilt={270}
//! onChange={({pan, tilt}) => ...} />` (ex.: um modal do menu FERRAMENTAS) e
//! envie `programmer.set_pan_tilt` no `onChange`.

export function PositionPad({
  pan,
  tilt,
  maxPan = 360,
  maxTilt = 270,
  onChange,
}: {
  pan: number;
  tilt: number;
  maxPan?: number;
  maxTilt?: number;
  onChange: (position: { pan: number; tilt: number }) => void;
}) {
  return (
    <div className="flex w-[150px] flex-col gap-1">
      <span className="text-[10px] tracking-[0.1em] text-muted uppercase">PAN / TILT</span>
      <button
        type="button"
        aria-label="Pad pan/tilt"
        title="Clique para posicionar (graus)"
        onClick={(event) => {
          const rect = event.currentTarget.getBoundingClientRect();
          const x = (event.clientX - rect.left) / rect.width;
          const y = (event.clientY - rect.top) / rect.height;
          onChange({
            pan: Math.round(Math.max(0, Math.min(1, x)) * maxPan),
            tilt: Math.round((1 - Math.max(0, Math.min(1, y))) * maxTilt),
          });
        }}
        className="relative h-[72px] w-full rounded border border-line bg-field"
      >
        <span
          className="absolute h-2 w-2 -translate-x-1/2 -translate-y-1/2 rounded-full bg-edit"
          style={{
            left: `${(pan / maxPan) * 100}%`,
            top: `${(1 - tilt / maxTilt) * 100}%`,
          }}
        />
      </button>
      <div className="flex items-center gap-1">
        <input
          aria-label="Pan"
          type="number"
          min={0}
          max={maxPan}
          value={pan}
          onChange={(event) => onChange({ pan: Number(event.target.value) || 0, tilt })}
          className="h-6 min-w-0 flex-1 rounded border border-line bg-field px-1 text-center font-mono text-[10px] text-ink"
        />
        <input
          aria-label="Tilt"
          type="number"
          min={0}
          max={maxTilt}
          value={tilt}
          onChange={(event) => onChange({ pan, tilt: Number(event.target.value) || 0 })}
          className="h-6 min-w-0 flex-1 rounded border border-line bg-field px-1 text-center font-mono text-[10px] text-ink"
        />
      </div>
    </div>
  );
}
