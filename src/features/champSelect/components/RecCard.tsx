// One counter-pick: champion, score and its two main points in a few words.
import type { CounterPick } from '../../../core/engine/types.ts';
import { useT } from '../../../shared/i18n/useT.ts';
import { useGameData } from '../../database/index.ts';
import { cardReasons, shortKey } from '../focus.ts';
import { Portrait } from './Portrait.tsx';

export function RecCard({ rec, active, onClick }: { rec: CounterPick; active: boolean; onClick: () => void }) {
  const t = useT();
  const data = useGameData();
  const why = cardReasons(rec.reasons).map((r) => t(shortKey(r), r.params)).join(', ');
  return (
    <button type="button" className="draft-rec" aria-pressed={active} onClick={onClick}>
      <span className="draft-rec-head">
        <Portrait id={rec.id} />
        <span className="draft-rec-id">
          <span className="draft-rec-name">{data.champName(rec.id)}</span>
          <span className="draft-rec-score cap num">{rec.score}</span>
        </span>
      </span>
      <span className="draft-rec-why">{why.charAt(0).toUpperCase() + why.slice(1)}</span>
      {active ? <span className="hz" aria-hidden="true" /> : null}
    </button>
  );
}
