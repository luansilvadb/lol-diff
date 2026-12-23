// The gold lead over the match as a filled area: the player's side above the zero line, the
// enemies' below. The mouse or the arrow keys pick a moment.
import { useId, type KeyboardEvent } from 'react';
import { DrawIn } from '../../../shared/ui/charts/DrawIn.tsx';
import { across, areaPath, nearestIndex, zeroLine, type LeadPoint } from '../goldViews.ts';

const WIDTH = 800;
const HEIGHT = 158;

interface Props {
  points: LeadPoint[];
  label: string;
  // The picked point, null for none, and how it reads.
  index: number | null;
  valueText: string;
  onPick: (index: number | null) => void;
}

export function LeadChart({ points, label, index, valueText, onPick }: Props) {
  const id = useId().replace(/:/g, '');
  const last = points.length - 1;
  const area = areaPath(points, WIDTH, HEIGHT);
  const zero = zeroLine(points) * HEIGHT;
  const move = (e: KeyboardEvent) => {
    const from = index ?? last;
    const to = { ArrowLeft: from - 1, ArrowRight: from + 1, Home: 0, End: last }[e.key];
    if (to === undefined) return;
    e.preventDefault();
    onPick(Math.min(last, Math.max(0, to)));
  };
  return (
    <div className="pg-plot" role="slider" tabIndex={0} aria-label={label} aria-valuemin={0} aria-valuemax={last} aria-valuenow={index ?? last}
      aria-valuetext={valueText} onKeyDown={move} onBlur={() => onPick(null)} onPointerLeave={() => onPick(null)}
      onPointerMove={(e) => {
        const box = e.currentTarget.getBoundingClientRect();
        onPick(nearestIndex(points, (e.clientX - box.left) / box.width));
      }}>
      <svg viewBox={`0 0 ${WIDTH} ${HEIGHT}`} preserveAspectRatio="none" aria-hidden="true">
        <defs>
          <clipPath id={`${id}a`}><path d={`M0 0H${WIDTH}V${Math.max(0, zero - 1)}H0z`} /></clipPath>
          <clipPath id={`${id}b`}><path d={`M0 ${Math.min(HEIGHT, zero + 1)}H${WIDTH}V${HEIGHT}H0z`} /></clipPath>
        </defs>
        <DrawIn width={WIDTH} height={HEIGHT}>
          <path className="pg-ahead" clipPath={`url(#${id}a)`} d={area} />
          <path className="pg-behind" clipPath={`url(#${id}b)`} d={area} />
        </DrawIn>
        <path className="pg-zero" d={`M0 ${zero}H${WIDTH}`} vectorEffect="non-scaling-stroke" />
      </svg>
      {index === null ? null : <span className="pg-cursor" style={{ left: `calc(${across(points, index) * 100}% - ${index === last ? 1 : 0}px)` }} />}
    </div>
  );
}
