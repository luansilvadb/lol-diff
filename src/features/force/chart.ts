// Where the four moments of a champion are drawn, in the units of the drawing itself. The average of
// the lane runs across the middle.
export const CHART = { width: 332, height: 232, middle: 108 };

const HALF = 91;
const [FIRST, STEP] = [42, 83];
// Closer to the average than this, a value written beside its point would sit on the line.
const NEAR = 13;

export interface ChartPoint { x: number; y: number; top: number; bottom: number; labelY: number; above: boolean }

export function chartPoints(moments: [number, number][], reach: number): ChartPoint[] {
  const heightOf = (value: number) => CHART.middle - (value / reach) * HALF;
  return moments.map(([value, margin], i) => {
    const y = heightOf(value);
    const aside = Math.abs(y - CHART.middle) >= NEAR ? 5 : value < 0 ? 18 : -9;
    return { x: FIRST + i * STEP, y, top: heightOf(value + margin), bottom: heightOf(value - margin), labelY: y + aside, above: value > 0 };
  });
}

// The name of the line goes between the first two points, on the side the first one is not.
export const averageLabel = (points: ChartPoint[]) => ({ x: FIRST + STEP / 2, y: CHART.middle + (points[0].y > CHART.middle ? -8 : 18) });

// Half of the 16px a small bar has: up or down from its middle.
export const barHeight = (value: number, peak: number) => Math.round(2 + Math.min(1, Math.abs(value) / peak) * 6);
