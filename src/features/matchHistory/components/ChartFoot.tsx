// Under the match chart: the first and last minute of its line, with the chart switcher between
// them.
import { fmtMinutes } from '../../../shared/lib/format.ts';
import { useT } from '../../../shared/i18n/useT.ts';
import { ActivePill } from '../../../shared/ui/motion/ActivePill.tsx';
import type { ChartView } from '../chartViews.ts';
import type { LeadPoint } from '../goldViews.ts';

interface Props {
  // None when the chart on screen has no time line.
  points: LeadPoint[] | undefined;
  offered: ChartView[];
  view: ChartView | null;
  rival: string;
  onChoose: (view: ChartView) => void;
}

export function ChartFoot({ points, offered, view, rival, onChoose }: Props) {
  const t = useT();
  return (
    <div className="num pg-chart-foot">
      <span>{points ? fmtMinutes(points[0][0] * 60) : ''}</span>
      {offered.length > 1 ? (
        <div className="pg-views pill-tabs">
          {offered.map((v) => (
            <button type="button" key={v} aria-pressed={v === view} onClick={() => onChoose(v)}>
              {v === view ? <ActivePill group="chart" radius={6} /> : null}
              {t(`postgame.view.${v}`, { champ: rival })}
            </button>
          ))}
        </div>
      ) : null}
      <span>{points ? fmtMinutes(points[points.length - 1][0] * 60) : ''}</span>
    </div>
  );
}
