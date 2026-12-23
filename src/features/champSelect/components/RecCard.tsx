// One counter-pick: champion, score and its two main points in a few words.
import type { CounterPick } from '../../../core/engine/types.ts';
import { useT } from '../../../shared/i18n/useT.ts';
import { cx } from '../../../shared/lib/format.ts';
import { useGameData } from '../../database/index.ts';
import { cardReasons, shortKey } from '../focus.ts';
import { Portrait } from './Portrait.tsx';

// From this length on a name is set smaller, so it stays beside the score.
const LONG_NAME = 11;

export function RecCard({ rec, active, onClick }: { rec: CounterPick; active: boolean; onClick: () => void }) {
  const t = useT();
  const data = useGameData();
  const name = data.champName(rec.id);
  const why = cardReasons(rec.reasons).map((r) => t(shortKey(r), r.params)).join(', ');
  return (
    <button type="button" className="draft-rec" aria-pressed={active} onClick={onClick}>
      <span className="draft-rec-head">
        <Portrait id={rec.id} />
        <span className="draft-rec-id">
          <span className={cx('draft-rec-name', name.length >= LONG_NAME && 'long')} title={name}>{name}</span>
          <span className="draft-rec-score cap num">{rec.score}</span>
        </span>
      </span>
      <span className="draft-rec-why">{why.charAt(0).toUpperCase() + why.slice(1)}</span>
      {active ? <span className="hz" aria-hidden="true" /> : null}
    </button>
  );
}
