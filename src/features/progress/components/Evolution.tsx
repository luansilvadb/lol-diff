// The number of each reading that had an answer, from the first to now, over the line of the human builds.
import type { ProgressReading } from '../../../core/data/types.ts';
import { useTranslator } from '../../../shared/i18n/useT.ts';
import { fmtSigned } from '../../../shared/lib/format.ts';
import { reachOf } from '../scale.ts';
import { laneIn, type Standing } from '../standings.ts';
import { dayText } from '../text.ts';
import { edgeOf, verdictOf } from '../verdict.ts';

const [WIDTH, HEIGHT, EDGE] = [360, 112, 12];
// The least the drawing shows to each side, in wins in 100.
const REACH = 4;

export function Evolution({ one, readings }: { one: Standing; readings: readonly ProgressReading[] }) {
  const { t, locale } = useTranslator();
  const known = readings.flatMap((reading) => {
    const lane = laneIn(reading, one.id, one.role);
    const edge = verdictOf(lane) === 'measuring' ? null : edgeOf(lane);
    return edge ? [{ at: reading.at, wins: edge.wins }] : [];
  });
  const reach = reachOf(REACH, known.map((point) => point.wins));
  const x = (i: number) => WIDTH - EDGE - ((known.length - 1 - i) * (WIDTH - 2 * EDGE)) / Math.max(1, known.length - 1);
  const y = (wins: number) => HEIGHT / 2 - (wins / reach) * (HEIGHT / 2 - EDGE);
  const said = (point: { at: string; wins: number }) => ({ day: dayText(point.at, locale), wins: fmtSigned(point.wins, locale, 1) });
  const single = known.length === 1;
  const label = known.map((point) => t('progress.point', said(point))).join('; ');
  return (
    <div className={`pr-evolution ${one.verdict}`}>
      <h3>{t('progress.evolution')}</h3>
      <svg viewBox={`0 0 ${WIDTH} ${HEIGHT}`} role="img" aria-label={label}>
        <line x1={0} x2={WIDTH} y1={HEIGHT / 2} y2={HEIGHT / 2} />
        <polyline points={known.map((point, i) => `${x(i)},${y(point.wins)}`).join(' ')} />
        <circle cx={x(known.length - 1)} cy={y(known[known.length - 1].wins)} r={6} />
      </svg>
      <div className="pr-ends" aria-hidden="true">
        <span>{single ? '' : t('progress.first')}</span><span>{t(single ? 'progress.first' : 'progress.now')}</span>
      </div>
    </div>
  );
}
