// The four moments of the match against the average of the lane, each with its margin.
import type { ChampionForce } from '../../../core/data/types.ts';
import { useTranslator } from '../../../shared/i18n/useT.ts';
import { fmtFixed, fmtSigned } from '../../../shared/lib/format.ts';
import { averageLabel, CHART, chartPoints } from '../chart.ts';

export function ForceChart({ moments, minutes, reach }: { moments: ChampionForce['moments']; minutes: number[]; reach: number }) {
  const { t, locale } = useTranslator();
  const points = chartPoints(moments, reach);
  const label = averageLabel(points);
  const said = moments.map(([value, margin], i) => t('force.moment', { n: minutes[i], value: fmtSigned(value, locale, 1), margin: fmtFixed(margin, locale, 1) }));
  return (
    <svg className="force-chart num" viewBox={`0 0 ${CHART.width} ${CHART.height}`} role="img" aria-label={said.join('; ')}>
      <line className="average" x1="0" x2={CHART.width} y1={CHART.middle} y2={CHART.middle} />
      <text className="middle" x={label.x} y={label.y}>{t('force.average')}</text>
      {points.map((p, i) => (
        <g key={minutes[i]}>
          <line className="margin" x1={p.x} x2={p.x} y1={p.top} y2={p.bottom} />
          <circle className={p.above ? 'above' : undefined} cx={p.x} cy={p.y} r="7" />
          <text className="value" x={p.x + 11} y={p.labelY}>{fmtSigned(moments[i][0], locale, 1)}</text>
          <text className="middle" x={p.x} y={CHART.height - 4}>{t('force.minute', { n: minutes[i] })}</text>
        </g>
      ))}
    </svg>
  );
}
