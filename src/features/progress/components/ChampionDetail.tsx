// One champion in one lane, with confidence and its history when an answer is available.
import { useEffect, useRef } from 'react';
import type { ProgressReading } from '../../../core/data/types.ts';
import { useTranslator } from '../../../shared/i18n/useT.ts';
import { cx } from '../../../shared/lib/format.ts';
import { ChampIcon } from '../../database/index.ts';
import type { Standing } from '../standings.ts';
import { figure, sentence } from '../text.ts';
import { Evolution } from './Evolution.tsx';
import { Games } from './Games.tsx';

interface Props { one: Standing; readings: readonly ProgressReading[]; onBack: () => void }

export function ChampionDetail({ one, readings, onBack }: Props) {
  const text = useTranslator();
  const back = useRef<HTMLButtonElement>(null);
  // Chosen from the list this takes the place of, the focus would be left on nothing.
  useEffect(() => { if (document.activeElement === document.body) back.current?.focus(); }, []);
  const { t } = text;
  const { text: large, words } = figure(one, text);
  const width = one.verdict === 'passes' ? 100 : one.confidence ?? 0;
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
        </div>
      </div>
      <div className="pr-say">
        <strong className={cx('pr-figure', words ? 'words' : 'disp', one.verdict === 'passes' && 'passes')}>{large}</strong>
        {words ? <p>{sentence(one, text)}</p> : null}
      </div>
      <div className={`pr-confidence-bar ${one.confidence === null ? 'measuring' : one.verdict}`} aria-hidden="true">
        {one.confidence === null ? null : <i style={{ width: `${width}%` }} />}
      </div>
      {one.confidence !== null ? <Evolution one={one} readings={readings} /> : null}
      <Games one={one} />
    </section>
  );
}
