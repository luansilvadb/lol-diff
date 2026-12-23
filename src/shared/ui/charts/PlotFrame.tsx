// The box of a chart that fills the space it is given: axis labels in HTML, the drawing in a
// stretched SVG, and a cursor that follows the pointer or the arrow keys. The cursor is held by
// the caller, so charts side by side can share it and show their reading where they like.
import type { ReactNode } from 'react';
import { fractionOf, keyIndex, nearestIndex, PLOT, topOf, type Domain } from './plot.ts';

export interface PlotCursor {
  index: number | null;
  onChange: (index: number | null) => void;
}

interface Props {
  xs: number[];
  x: Domain;
  y: Domain;
  cursor: PlotCursor;
  label: string;
  // What a screen reader says for one point.
  valueText: (index: number) => string;
  yTicks?: { value: number; text: string }[];
  xTicks?: { value: number; text: string; edge?: 'start' | 'end' }[];
  // Drawn inside the SVG (1000 x 1000).
  children: ReactNode;
  // HTML placed over the drawing: dots, markers and labels.
  over?: ReactNode;
  // Space kept free above the drawing, for marker labels.
  headroom?: number;
  // Widths of the label columns beside the plot.
  left?: number;
  right?: ReactNode;
  rightWidth?: number;
}

export const percent = (fraction: number) => `${Math.round(fraction * 10000) / 100}%`;

export function PlotFrame({ xs, x, y, cursor, label, valueText, yTicks = [], xTicks = [], children, over, headroom = 0, left = 0, right, rightWidth = 0 }: Props) {
  const index = cursor.index !== null && cursor.index < xs.length ? cursor.index : null;
  const last = xs.length - 1;
  return (
    <>
      <div className="plot">
        <div className="plot-area" style={{ left, right: rightWidth, top: headroom }}>
          <svg viewBox={`0 0 ${PLOT} ${PLOT}`} preserveAspectRatio="none" aria-hidden="true">
            {yTicks.map((t) => <path key={t.value} className="plot-grid" d={`M0 ${topOf(t.value, y) * PLOT}H${PLOT}`} />)}
            {children}
          </svg>
          {yTicks.map((t) => <span key={t.value} className="plot-y num" style={{ top: percent(topOf(t.value, y)), width: Math.max(0, left - 8), left: -left }}>{t.text}</span>)}
          {right}
        </div>
        <div className="plot-over" style={{ left, right: rightWidth }}>
          {over}
          {index !== null ? <span className="plot-cursor" aria-hidden="true" style={{ left: percent(fractionOf(xs[index], x)), top: headroom }} /> : null}
          <div className="plot-target" role="slider" tabIndex={0} aria-label={label} style={{ top: headroom }}
            aria-valuemin={0} aria-valuemax={last} aria-valuenow={index ?? last} aria-valuetext={valueText(index ?? last)}
            onPointerMove={(e) => {
              const box = e.currentTarget.getBoundingClientRect();
              cursor.onChange(nearestIndex((e.clientX - box.left) / Math.max(1, box.width), xs, x));
            }}
            onPointerLeave={() => cursor.onChange(null)}
            onBlur={() => cursor.onChange(null)}
            onKeyDown={(e) => {
              const next = keyIndex(e.key, index, xs.length);
              if (next === undefined) return;
              e.preventDefault();
              cursor.onChange(next);
            }} />
        </div>
      </div>
      {xTicks.length ? (
        <div className="plot-x num" aria-hidden="true" style={{ marginLeft: left, marginRight: rightWidth }}>
          {xTicks.map((t) => <span key={t.value} className={t.edge ?? ''} style={{ left: percent(fractionOf(t.value, x)) }}>{t.text}</span>)}
        </div>
      ) : null}
    </>
  );
}
