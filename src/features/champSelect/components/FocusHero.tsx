// The champion in focus: name, title, win rate against the lane opponent, once who that is and how
// the two do is known, and the main reasons.
// Another champion comes in from the side, and the score rolls from one to the other.
import { useRef } from 'react';
import type { CounterPick } from '../../../core/recommendation/generatedTypes.ts';
import { useEntrance } from '../../../shared/hooks/useEntrance.ts';
import { useTranslator } from '../../../shared/i18n/useT.ts';
import { cx, fmtRate, rateFromOffset } from '../../../shared/lib/format.ts';
import { Counter } from '../../../shared/ui/motion/Counter.tsx';
import { useGameData } from '../../database/index.ts';
import { hasLongName, headlineReasons } from '../focus.ts';
import { ReasonList } from './ReasonList.tsx';

export function FocusHero({ pick, championId, opponent }: { pick: CounterPick | null; championId: string; opponent: string | null }) {
  const { t, locale } = useTranslator();
  const c = useGameData().champ(championId);
  const hero = useRef<HTMLDivElement>(null);
  useEntrance(hero, championId, { items: '.draft-title-name > *, .draft-reasons li', from: 'translateX(-28px)' });
  if (!c) return null;
  return (
    <div ref={hero} className="draft-hero">
      <div className="draft-title">
        <div className="draft-title-name">
          <h1 className={cx('disp', hasLongName(c.name) && 'long')}>{c.name}</h1>
          <p>{c.title}</p>
        </div>
        {pick?.measured ? (
          <div className="draft-score" title={t('draft.scoreHint')}>
            <strong className="cap num"><Counter value={rateFromOffset(pick.score)} format={(rate) => fmtRate(rate, locale)} /></strong>
            <span>{t('draft.scoreVs', { enemy: opponent })}</span>
          </div>
        ) : null}
      </div>
      {pick ? <ReasonList reasons={headlineReasons(pick.reasons)} /> : null}
    </div>
  );
}
