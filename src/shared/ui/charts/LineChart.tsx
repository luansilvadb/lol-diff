// Line chart of one series, drawn at the container's real pixel width (redrawn on resize), with a
// crosshair tooltip. The series colour carries identity only; values use text colours.
import { useState } from 'react';
import { zoomOf } from '../../lib/zoom.ts';
import { ChartTip } from './ChartTip.tsx';
import { Crosshair } from './Crosshair.tsx';
import { CHART_HEIGHT, COLORS, layout, nearestX, type ChartOptions, type Series } from './chartLayout.ts';
import { DrawIn } from './DrawIn.tsx';
import { useWidth } from './useWidth.ts';

export function LineChart({ series, ...opts }: ChartOptions & { series: Series }) {
  const [ref, width] = useWidth<HTMLDivElement>();
  const [hoverX, setHoverX] = useState<number | null>(null);
  if (series.points.length < 2) return <div className="chart-empty muted small">—</div>;
  const xFmt = opts.xFmt ?? String;
  const yFmt = opts.yFmt ?? String;
  const l = width ? layout(series, opts, width) : null;
  return (
    <figure className="chart-figure">
      <div className="chart" ref={ref}>
        {l ? (
          <svg width={width} height={CHART_HEIGHT} viewBox={`0 0 ${width} ${CHART_HEIGHT}`} role="img">
            {l.yTicks.map((v) => (
              <g key={`y${v}`}>
                <line x1={l.pad.l} x2={width - l.pad.r} y1={l.Y(v)} y2={l.Y(v)} stroke={COLORS.grid} strokeWidth={1} />
                <text x={l.pad.l - 6} y={l.Y(v) + 4} textAnchor="end" className="chart-axis">{yFmt(v)}</text>
              </g>
            ))}
            {l.xTicks.map((v) => <text key={`x${v}`} x={l.X(v)} y={CHART_HEIGHT - 6} textAnchor="middle" className="chart-axis">{xFmt(v)}</text>)}
            <DrawIn width={width} height={CHART_HEIGHT}><path d={l.path} fill="none" stroke={series.color} strokeWidth={2} strokeLinejoin="round" /></DrawIn>
            {hoverX !== null ? <Crosshair layout={l} series={series} x={hoverX} /> : null}
            <rect x={l.pad.l} y={0} width={Math.max(0, width - l.pad.l - l.pad.r)} height={CHART_HEIGHT} fill="transparent"
              onPointerMove={(e) => {
                const svg = e.currentTarget.ownerSVGElement!;
                setHoverX(nearestX(l, (e.clientX - svg.getBoundingClientRect().left) / zoomOf(svg)));
              }}
              onPointerLeave={() => setHoverX(null)} />
          </svg>
        ) : null}
        <ChartTip layout={l} series={series} x={hoverX} xFmt={xFmt} yFmt={yFmt} />
      </div>
    </figure>
  );
}
