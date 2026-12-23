// A percentage set by dragging: the value follows at once and is saved on release.
import { useId, type CSSProperties } from 'react';
import { sliderFill } from '../slider.ts';

interface Props { label: string; value: number; min: number; max: number; step?: number; onChange: (value: number) => void; onCommit: () => void }

export function RangeSetting({ label, value, min, max, step = 1, onChange, onCommit }: Props) {
  const id = useId();
  return (
    <div className="set-range-block">
      <div className="set-range-head">
        <label htmlFor={id}>{label}</label>
        <span className="cap num">{`${value}%`}</span>
      </div>
      <input id={id} type="range" className="set-range" min={min} max={max} step={step} value={value} style={{ '--fill': sliderFill(value, min, max) } as CSSProperties}
        onChange={(e) => onChange(Number(e.target.value))} onPointerUp={onCommit} onKeyUp={onCommit} onBlur={onCommit} />
    </div>
  );
}
