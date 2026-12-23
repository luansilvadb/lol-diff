// What kind of champion this is: its ratings out of three and the effects its kit has.
import { useRef } from 'react';
import { useEntrance } from '../../../shared/hooks/useEntrance.ts';
import { useT } from '../../../shared/i18n/useT.ts';
import type { UiChampion } from '../types.ts';

const TRAITS = ['hardCC', 'slow', 'dash', 'heal', 'shield', 'stealth', 'untargetable', 'percentHp', 'trueDamage', 'execute', 'longRange'];
const SEGMENTS = [1, 2, 3];

export function ChampionProfile({ champion: c }: { champion: UiChampion }) {
  const t = useT();
  const traits = TRAITS.filter((k) => c.traits[k] > 0);
  const card = useRef<HTMLElement>(null);
  useEntrance(card, null, { items: '.on', from: 'scaleX(0)', fade: false, delay: 0.25 });
  return (
    <section ref={card} className="sup cp-card">
      <h2 className="cap">{t('champion.ratings')}</h2>
      <ul className="cp-ratings">
        {Object.entries(c.ratings).map(([key, value]) => (
          <li key={key} aria-label={t('champion.rating', { name: t(`rating.${key}`), n: value })}>
            <span>{t(`rating.${key}`)}</span>
            <span className="cp-segments" aria-hidden="true">
              {SEGMENTS.map((n) => <span key={n} className={n <= value ? 'on' : ''} />)}
            </span>
          </li>
        ))}
      </ul>
      {traits.length ? (
        <>
          <h3>{t('champion.traits')}</h3>
          <ul className="cp-traits">
            {traits.map((k) => <li key={k}>{`${t(`trait.${k}`)}${c.traits[k] > 1 ? ` ×${c.traits[k]}` : ''}`}</li>)}
          </ul>
        </>
      ) : null}
    </section>
  );
}
