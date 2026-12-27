// One suggestion: champion, win rate and its two main points in a few words. When the draft changes
// the order, the cards that stay move to their new places.
import * as m from 'motion/react-m';
import type { CounterPick } from '../../../core/recommendation/generatedTypes.ts';
import { useTranslator } from '../../../shared/i18n/useT.ts';
import { cascadeDelay } from '../../../shared/lib/cascade.ts';
import { cx, fmtWinRate } from '../../../shared/lib/format.ts';
import { EASE_OUT, GLIDE } from '../../../shared/ui/motion/transitions.ts';
import { useGameData } from '../../database/index.ts';
import { cardReasons, shortKey } from '../focus.ts';
import { Portrait } from './Portrait.tsx';

// From this length on a name is set smaller, so it stays beside the score.
const LONG_NAME = 11;

interface Props { rec: CounterPick; place: number; count: number; active: boolean; onClick: () => void }

export function RecCard({ rec, place, count, active, onClick }: Props) {
  const { t, locale } = useTranslator();
  const data = useGameData();
  const name = data.champName(rec.id);
  const why = cardReasons(rec.reasons).map((r) => t(shortKey(r), r.params)).join(', ');
  return (
    <m.button type="button" className="draft-rec" aria-pressed={active} onClick={onClick} layout="position" layoutDependency={place}
      initial={{ opacity: 0, y: 18 }} animate={{ opacity: 1, y: 0, transition: { duration: 0.45, ease: EASE_OUT, delay: cascadeDelay(place, count) } }}
      whileHover={{ y: -3 }} whileTap={{ scale: 0.98 }} transition={GLIDE}>
      <span className="draft-rec-head">
        <Portrait id={rec.id} />
        <span className="draft-rec-id">
          <span className={cx('draft-rec-name', name.length >= LONG_NAME && 'long')} title={name}>{name}</span>
          <span className="draft-rec-score cap num">{fmtWinRate(rec.measured ? rec.score : null, locale)}</span>
        </span>
      </span>
      <span className="draft-rec-why">{why.charAt(0).toUpperCase() + why.slice(1)}</span>
    </m.button>
  );
}
