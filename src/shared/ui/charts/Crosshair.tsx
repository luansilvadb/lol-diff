// The hover line and the series' dot at the hovered x.
import { COLORS, valueAt, type Layout, type Series } from './chartLayout.ts';

export function Crosshair({ layout: l, series, x }: { layout: Layout; series: Series; x: number }) {
  const v = valueAt(series, x);
  return (
    <>
      <line x1={l.X(x)} x2={l.X(x)} y1={l.pad.t} y2={l.height - l.pad.b} stroke={COLORS.axis} strokeWidth={1} />
      {v === null ? null : <circle cx={l.X(x)} cy={l.Y(v)} r={4} fill={series.color} stroke="var(--night-1)" strokeWidth={2} />}
    </>
  );
}
