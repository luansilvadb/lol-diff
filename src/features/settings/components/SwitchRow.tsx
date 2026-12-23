// A setting that is on or off: the whole row is the switch.
export function SwitchRow({ label, hint, on, onToggle }: { label: string; hint?: string; on: boolean; onToggle: () => void }) {
  return (
    <button type="button" className="set-row" role="switch" aria-checked={on} onClick={onToggle}>
      <span className="set-row-text">
        <strong>{label}</strong>
        {hint ? <span className="set-note">{hint}</span> : null}
      </span>
      <span className="set-switch" aria-hidden="true" />
    </button>
  );
}
