// The top of the champion page, over the art: the way back, the name, what the champion is and
// how the player has done with it.
import type { ReactNode } from 'react';
import { useT } from '../../../shared/i18n/useT.ts';
import { kitLine, recordLine } from '../championText.ts';
import type { ChampionRecord } from '../record.ts';
import type { UiChampion } from '../types.ts';

interface Props {
  champion: UiChampion;
  record: ChampionRecord;
  enemy: string | null;
  back: string;
  onBack: () => void;
  children: ReactNode;
}

export function ChampionHero({ champion: c, record, enemy, back, onBack, children }: Props) {
  const t = useT();
  return (
    <>
      <button type="button" className="cp-back" onClick={onBack}>
        <svg aria-hidden="true" width="18" height="18" viewBox="0 0 18 18" fill="none" stroke="currentColor" strokeWidth="1.7" strokeLinecap="round" strokeLinejoin="round">
          <path d="M11 4L6 9l5 5" />
        </svg>
        {back}
      </button>
      <section className="cp-hero" aria-label={c.name}>
        <div>
          <h1 className="disp cp-title">{c.name}</h1>
          <div className="cp-intro">
            <p className="cp-epithet">{c.title}</p>
            <p className="cp-about">{kitLine(c, t)}</p>
            <p className="cp-about">
              <span>{t('champion.history', { record: recordLine(record.games, record.wins, t) })}</span>{' '}
              {enemy ? <span>{t('champion.historyVs', { enemy, record: recordLine(record.vsGames, record.vsWins, t) })}</span> : null}
            </p>
          </div>
        </div>
        {children}
      </section>
    </>
  );
}
