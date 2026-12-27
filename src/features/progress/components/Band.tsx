// The number on a line around the human builds, inside the stretch the truth is in.
import type { Verdict } from '../../../core/data/types.ts';
import { useTranslator } from '../../../shared/i18n/useT.ts';
import { place, reachOf } from '../scale.ts';
import { spanText } from '../text.ts';
import type { Edge } from '../verdict.ts';

// The least the line shows to each side, in wins in 100.
const REACH = 5;

export function Band({ edge, verdict }: { edge: Edge; verdict: Verdict }) {
  const text = useTranslator();
  const { wins, margin } = edge;
  const [low, high] = [wins - margin, wins + margin];
  const reach = reachOf(REACH, [low, high]);
  const label = spanText(edge, text);
  return (
    <div>
      <div className="pr-line pr-band" role="img" aria-label={label} title={label}>
        <i style={{ left: `${place(low, reach)}%`, width: `${place(high, reach) - place(low, reach)}%` }} />
        <b className={verdict} style={{ left: `${place(wins, reach)}%` }} />
      </div>
      <div className="pr-ends" aria-hidden="true">
        <span>{text.t('progress.loses')}</span><span>{text.t('progress.humanBuilds')}</span><span>{text.t('progress.passes')}</span>
      </div>
    </div>
  );
}
