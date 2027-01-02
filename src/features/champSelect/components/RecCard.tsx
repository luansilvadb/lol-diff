// One suggestion: champion, win rate in this draft, once somebody else is in it, and its two main
// points in a few words; with none the card is only as tall as its name. When the draft changes the
// order, the cards that stay move to their new places.
import * as m from 'motion/react-m';
import type { CounterPick } from '../../../core/recommendation/generatedTypes.ts';
import { useTranslator } from '../../../shared/i18n/useT.ts';
import { cascadeDelay } from '../../../shared/lib/cascade.ts';
import { cx, fmtWinRate } from '../../../shared/lib/format.ts';
import { EASE_OUT, GLIDE } from '../../../shared/ui/motion/transitions.ts';
import { useGameData } from '../../database/index.ts';
import { cardLine } from '../focus.ts';
import { Portrait } from './Portrait.tsx';

// From this length on a name is set smaller, so it stays beside the score.
const LONG_NAME = 11;
// Cards in sight at once (draft-focus.css): only they come in one after the other.
const IN_SIGHT = 6;

interface Props { rec: CounterPick; place: number; active: boolean; onClick: () => void }

export function RecCard({ rec, place, active, onClick }: Props) {
  const { t, locale } = useTranslator();
  const data = useGameData();
  const name = data.champName(rec.id);
  const why = cardLine(rec.reasons, t);
  return (
    <m.button type="button" className="draft-rec" aria-pressed={active} onClick={onClick} layout="position" layoutDependency={place}
      initial={{ opacity: 0, y: 18 }} animate={{ opacity: 1, y: 0, transition: { duration: 0.45, ease: EASE_OUT, delay: cascadeDelay(Math.min(place, IN_SIGHT - 1), IN_SIGHT) } }}
      whileHover={{ y: -3 }} whileTap={{ scale: 0.98 }} transition={GLIDE}>
      <span className="draft-rec-head">
        <Portrait id={rec.id} />
        <span className="draft-rec-id">
          <span className={cx('draft-rec-name', name.length >= LONG_NAME && 'long')} title={name}>{name}</span>
          {rec.measured ? <span className="draft-rec-score cap num">{fmtWinRate(rec.score, locale)}</span> : null}
        </span>
      </span>
      {why ? <span className="draft-rec-why" title={why}>{why}</span> : null}
    </m.button>
  );
}
