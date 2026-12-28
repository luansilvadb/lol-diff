// Confidence across readings, from the first answer to the newest one. With a single answer there is
// nothing to draw: a lone dot would look like a chart that failed.
import type { ProgressReading } from '../../../core/data/types.ts';
import { confidenceOf } from '../confidence.ts';
import { useTranslator } from '../../../shared/i18n/useT.ts';
import { laneIn, type Standing } from '../standings.ts';
import { dayText, scoreText } from '../text.ts';
import { edgeOf, runeEdgeOf, verdictOf } from '../verdict.ts';

const [WIDTH, HEIGHT, EDGE] = [360, 112, 12];

export function Evolution({ one, readings }: { one: Standing; readings: readonly ProgressReading[] }) {
  const { t, locale } = useTranslator();
  const known = readings.flatMap((reading) => {
    const lane = laneIn(reading, one.id, one.role);
    const confidence = confidenceOf(verdictOf(lane), edgeOf(lane), runeEdgeOf(lane));
    return confidence === null ? [] : [{ at: reading.at, confidence }];
  });
  if (known.length < 2) return null;
  const x = (i: number) => WIDTH - EDGE - ((known.length - 1 - i) * (WIDTH - 2 * EDGE)) / (known.length - 1);
  const y = (confidence: number) => HEIGHT - EDGE - (confidence / 100) * (HEIGHT - 2 * EDGE);
  const said = (point: { at: string; confidence: number }) => `${dayText(point.at, locale)}: ${scoreText(point.confidence, t)}`;
  const label = known.map(said).join('; ');
  return (
    <div className={`pr-evolution ${one.verdict}`}>
      <h3>{t('progress.evolution')}</h3>
      <svg viewBox={`0 0 ${WIDTH} ${HEIGHT}`} role="img" aria-label={label}>
        <line x1={0} x2={WIDTH} y1={HEIGHT / 2} y2={HEIGHT / 2} />
        <polyline points={known.map((point, i) => `${x(i)},${y(point.confidence)}`).join(' ')} />
        <circle cx={x(known.length - 1)} cy={y(known[known.length - 1].confidence)} r={6} />
      </svg>
      <div className="pr-ends">
        <span>{scoreText(known[0].confidence, t)}</span>
        <i aria-hidden="true">→</i>
        <span>{scoreText(known[known.length - 1].confidence, t)}</span>
      </div>
    </div>
  );
}
