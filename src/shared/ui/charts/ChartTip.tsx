// The tooltip of the hovered x: the series' value there, placed beside the crosshair and kept
// inside the chart.
import { useLayoutEffect, useRef, useState } from 'react';
import { valueAt, type Layout, type Series } from './chartLayout.ts';

interface Props {
  layout: Layout | null;
  series: Series;
  x: number | null;
  xFmt: (v: number) => string;
  yFmt: (v: number) => string;
}

export function ChartTip({ layout: l, series, x, xFmt, yFmt }: Props) {
  const ref = useRef<HTMLDivElement>(null);
  const [left, setLeft] = useState(0);
  useLayoutEffect(() => {
    if (!l || x === null || !ref.current) return;
    const w = ref.current.offsetWidth;
    const right = Math.min(l.X(x) + 12, l.width - w - 4);
    setLeft(right < l.X(x) && l.X(x) - w - 12 > 0 ? l.X(x) - w - 12 : right);
  }, [l, x]);
  if (!l || x === null) return <div className="chart-tip" hidden />;
  const v = valueAt(series, x);
  return (
    <div className="chart-tip" ref={ref} style={{ left, top: l.pad.t }}>
      <div className="chart-tip-x">{xFmt(x)}</div>
      <div className="chart-tip-row">
        <i style={{ background: series.color }} /><strong>{v === null ? '—' : yFmt(v)}</strong><span>{series.label}</span>
      </div>
    </div>
  );
}
