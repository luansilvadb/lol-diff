// The figures of the matches in the list and the strip of the latest results.
import { useT, useTranslator } from '../../../shared/i18n/useT.ts';
import { figuresOf, recentResults } from '../figures.ts';
import { oneDecimal, recordText, whole } from '../historyText.ts';
import type { MatchRowData } from '../matchList.ts';
import { ResultBars } from './ResultBars.tsx';

export function HistorySummary({ rows }: { rows: MatchRowData[] }) {
  const t = useT();
  const { locale } = useTranslator();
  const f = figuresOf(rows);
  const results = recentResults(rows);
  const figure = (label: string, value: string, lead = false) => (
    <div className={lead ? 'hs-lead' : undefined}><dt>{label}</dt><dd className="cap">{value}</dd></div>
  );
  return (
    <section className="hs-summary num" aria-label={t('history.summaryLabel')}>
      <dl className="hs-figures">
        {figure(recordText(f.wins, f.losses, t), whole(f.winrate), true)}
        {figure(t('history.kdaAvg'), oneDecimal(f.kda, locale))}
        {figure(t('history.csPerMin'), oneDecimal(f.csm, locale))}
        {figure(t('history.teamKills'), whole(f.kp))}
      </dl>
      {/* The bars stop at 44px: the strip is only as wide as they can fill. */}
      <div className="hs-form" style={{ maxWidth: Math.max(330, results.length * 50) }}>
        <ResultBars results={results} />
        {/* The hint stays off the bars, which have one each. */}
        <div className="hs-legend" title={f.games > results.length ? t('history.stripRecent', { n: results.length }) : undefined}>
          <span>{t('history.stripAbove')}</span><span>{t('history.stripNewest')}</span>
        </div>
      </div>
    </section>
  );
}
