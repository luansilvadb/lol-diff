// Two sides over time from zero: the first as a solid line with a round mark, the second dashed
// with a diamond, so they tell apart without colour. Their latest values are written at the end.
import { COLORS } from './chartLayout.ts';
import { DrawIn } from './DrawIn.tsx';
import { PlotFrame, percent, type PlotCursor } from './PlotFrame.tsx';
import { endLabelTops, fractionOf, fromZero, linePath, PLOT, topOf, valueTicks, type Domain } from './plot.ts';

interface Props {
  xs: number[];
  first: number[];
  second: number[];
  step?: boolean;
  // The least the axis reaches.
  floor?: number;
  cursor: PlotCursor;
  label: string;
  valueText: (index: number) => string;
  format: (v: number) => string;
  xTicks: { value: number; text: string; edge?: 'start' | 'end' }[];
}

export function SeriesPlot({ xs, first, second, step = false, floor, cursor, label, valueText, format, xTicks }: Props) {
  const x: Domain = [xs[0], xs[xs.length - 1]];
  const y = fromZero([...first, ...second], floor);
  const last = xs.length - 1;
  const index = cursor.index !== null && cursor.index <= last ? cursor.index : last;
  const left = percent(fractionOf(xs[index], x));
  // When the two marks would cover each other the round one grows and shows around the diamond.
  const close = Math.abs(topOf(first[index], y) - topOf(second[index], y)) < 0.06;
  const [firstTop, secondTop] = endLabelTops(topOf(first[last], y), topOf(second[last], y));
  return (
    <PlotFrame xs={xs} x={x} y={y} cursor={cursor} label={label} valueText={valueText} xTicks={xTicks} left={48} rightWidth={52}
      yTicks={valueTicks(y).map((v) => ({ value: v, text: format(v) }))}
      right={(
        <>
          <span className="plot-end first num" style={{ top: percent(firstTop) }}>{format(first[last])}</span>
          <span className="plot-end second num" style={{ top: percent(secondTop) }}>{format(second[last])}</span>
        </>
      )}
      over={(
        <>
          <span className={`plot-dot first ${close ? 'behind' : ''}`} aria-hidden="true" style={{ left, top: percent(topOf(first[index], y)) }} />
          <span className="plot-dot second" aria-hidden="true" style={{ left, top: percent(topOf(second[index], y)) }} />
        </>
      )}>
      <DrawIn width={PLOT} height={PLOT}>
        <path d={linePath(xs, first, x, y, step)} fill="none" stroke={COLORS.ally} strokeWidth={2} strokeLinejoin="round" vectorEffect="non-scaling-stroke" />
        <path d={linePath(xs, second, x, y, step)} fill="none" stroke={COLORS.enemy} strokeWidth={2} strokeDasharray="6 4" strokeLinejoin="round" vectorEffect="non-scaling-stroke" />
      </DrawIn>
    </PlotFrame>
  );
}
