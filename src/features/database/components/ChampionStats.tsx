// Champion stats at a level chosen with a slider.
import { useState } from 'react';
import { useT, useTranslator } from '../../../shared/i18n/useT.ts';
import { MAX_LEVEL, statRows } from '../championStats.ts';

export function ChampionStats({ stats }: { stats: Record<string, number> }) {
  const t = useT();
  const { locale } = useTranslator();
  const [level, setLevel] = useState(1);
  return (
    <section className="sup cp-card">
      <div className="cp-head">
        <h2 className="cap">{t('champion.stats')}</h2>
        <label className="cp-level">
          <span className="num">{t('champion.level', { n: level })}</span>
          <input type="range" min={1} max={MAX_LEVEL} value={level} onChange={(e) => setLevel(Number(e.target.value))} />
        </label>
      </div>
      <dl className="cp-stats">
        {statRows(stats, level, locale).map(([key, value]) => (
          <div key={key}>
            <dt>{t(key)}</dt>
            <dd className="num">{value}</dd>
          </div>
        ))}
      </dl>
    </section>
  );
}
