// A lead over time: the area above zero in one side's colour, below it in the other's. Which
// side is which is told by the position and by the labels around it, never by colour alone.
import { useId, type ReactNode } from 'react';
import { COLORS } from './chartLayout.ts';
import { DrawIn } from './DrawIn.tsx';
import { PlotFrame, percent, type PlotCursor } from './PlotFrame.tsx';
import { areaPath, fractionOf, leadDomain, PLOT, topOf, valueTicks, type Domain } from './plot.ts';

interface Props {
  xs: number[];
  ys: number[];
  cursor: PlotCursor;
  label: string;
  valueText: (index: number) => string;
  xTicks: { value: number; text: string; edge?: 'start' | 'end' }[];
  // Value grid with labels; without it only the baseline is drawn.
  yFormat?: (v: number) => string;
  over?: (x: Domain, y: Domain) => ReactNode;
  headroom?: number;
  left?: number;
}

export function LeadPlot({ xs, ys, cursor, label, valueText, xTicks, yFormat, over, headroom = 0, left = 0 }: Props) {
  const id = useId().replace(/:/g, '');
  const x: Domain = [xs[0], xs[xs.length - 1]];
  const y = leadDomain(ys);
  const zero = topOf(0, y) * PLOT;
  const area = areaPath(xs, ys, x, y);
  const last = ys.length - 1;
  const index = cursor.index ?? last;
  return (
    <PlotFrame xs={xs} x={x} y={y} cursor={cursor} label={label} valueText={valueText} xTicks={xTicks} headroom={headroom} left={left}
      yTicks={yFormat ? valueTicks(y).map((v) => ({ value: v, text: yFormat(v) })) : []}
      over={(
        <>
          {over?.(x, y)}
          {yFormat ? (
            <span className="plot-dot lead" aria-hidden="true"
              style={{ left: percent(fractionOf(xs[index] ?? x[1], x)), top: `calc(${headroom}px + (100% - ${headroom}px) * ${topOf(ys[index] ?? 0, y)})` }} />
          ) : null}
        </>
      )}>
      <defs>
        <clipPath id={`${id}up`}><rect x={0} y={0} width={PLOT} height={Math.max(0, zero - 2)} /></clipPath>
        <clipPath id={`${id}down`}><rect x={0} y={zero + 2} width={PLOT} height={PLOT - zero} /></clipPath>
      </defs>
      <DrawIn width={PLOT} height={PLOT}>
        <path d={area} fill={COLORS.ally} clipPath={`url(#${id}up)`} />
        <path d={area} fill={COLORS.enemy} clipPath={`url(#${id}down)`} />
      </DrawIn>
      <path className="plot-base" d={`M0 ${zero}H${PLOT}`} />
    </PlotFrame>
  );
}
