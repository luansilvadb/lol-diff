// One champion in one lane: the verdict, the number and how sure it is, how it came to be and from
// how many matches.
import { useEffect, useRef } from 'react';
import type { ProgressReading } from '../../../core/data/types.ts';
import { useTranslator } from '../../../shared/i18n/useT.ts';
import { cx } from '../../../shared/lib/format.ts';
import { ChampIcon } from '../../database/index.ts';
import type { Standing } from '../standings.ts';
import { figure, sentence, verdictText } from '../text.ts';
import { edgeOf } from '../verdict.ts';
import { Band } from './Band.tsx';
import { Evolution } from './Evolution.tsx';
import { Games } from './Games.tsx';

interface Props { one: Standing; readings: readonly ProgressReading[]; onBack: () => void }

export function ChampionDetail({ one, readings, onBack }: Props) {
  const text = useTranslator();
  const back = useRef<HTMLButtonElement>(null);
  // Chosen from the list this takes the place of, the focus would be left on nothing.
  useEffect(() => { if (document.activeElement === document.body) back.current?.focus(); }, []);
  const { t } = text;
  const edge = one.verdict === 'measuring' ? null : edgeOf(one.lane);
  const { text: large, words } = figure(one, text);
  return (
    <section className="sup set-panel pr-card pr-detail" aria-label={one.name}>
      <button ref={back} type="button" className="btn small" onClick={onBack}>
        <svg width="16" height="16" viewBox="0 0 16 16" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round" aria-hidden="true"><path d="M10 3 5 8l5 5" /></svg>
        {t('progress.back')}
      </button>
      <div className="pr-who">
        <ChampIcon id={one.id} />
        <div>
          <h2>{one.name}{one.role ? <small>{t(`role.${one.role}`)}</small> : null}</h2>
          <span><i className={`pr-mark ${one.verdict}`} aria-hidden="true" />{verdictText(one, t)}</span>
        </div>
      </div>
      <div className="pr-say">
        <strong className={cx('pr-figure', words ? 'words' : 'disp', one.verdict)}>{large}</strong>
        <p>{sentence(one, text)}</p>
      </div>
      {edge ? <Band edge={edge} verdict={one.verdict} /> : null}
      {edge ? <Evolution one={one} readings={readings} /> : null}
      <Games one={one} />
    </section>
  );
}
