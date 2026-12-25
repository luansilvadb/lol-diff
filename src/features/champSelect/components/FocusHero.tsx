// The champion in focus: name, title, score against the lane opponent and the main reasons.
// Another champion comes in from the side, and the score rolls from one to the other.
import { useRef } from 'react';
import type { CounterPick } from '../../../core/recommendation/generatedTypes.ts';
import { useEntrance } from '../../../shared/hooks/useEntrance.ts';
import { useT } from '../../../shared/i18n/useT.ts';
import { cx } from '../../../shared/lib/format.ts';
import { Counter } from '../../../shared/ui/motion/Counter.tsx';
import { useGameData } from '../../database/index.ts';
import { hasLongName, headlineReasons } from '../focus.ts';
import { ReasonList } from './ReasonList.tsx';

const whole = (score: number) => String(Math.round(score));

export function FocusHero({ pick, championId, opponent }: { pick: CounterPick | null; championId: string; opponent: string | null }) {
  const t = useT();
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
        {pick ? (
          <div className="draft-score">
            <strong className="cap num"><Counter value={pick.score} format={whole} /></strong>
            <span>{opponent ? t('draft.scoreVs', { enemy: opponent }) : t('draft.scoreBlind')}</span>
          </div>
        ) : null}
      </div>
      {pick ? <ReasonList reasons={headlineReasons(pick.reasons)} /> : null}
    </div>
  );
}
