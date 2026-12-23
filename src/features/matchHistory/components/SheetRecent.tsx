// The figures of the player's recent games, the streak and the strip of results.
import { useT, useTranslator } from '../../../shared/i18n/useT.ts';
import { oneDecimal, recordText, whole } from '../historyText.ts';
import type { SheetStats } from '../sheetModel.ts';
import { ResultBars } from './ResultBars.tsx';

const tone = (winrate: number | null) => (winrate === null || winrate === 0.5 ? '' : winrate > 0.5 ? 'win' : 'loss');

export function SheetRecent({ stats, championId }: { stats: SheetStats; championId: string | null }) {
  const t = useT();
  const { locale } = useTranslator();
  const { figures: f, streak, onChampion: on, results } = stats;
  const title = f.games === 1 ? t('player.lastOne') : t('player.lastN', { n: f.games });
  const split = t('player.kdaSplit', { k: oneDecimal(f.k, locale), d: oneDecimal(f.d, locale), a: oneDecimal(f.a, locale) });
  const figure = (label: string, value: string, color = '') => <div><dt>{label}</dt><dd className={`cap ${color}`}>{value}</dd></div>;
  return (
    <section className="ficha-recent" aria-label={title}>
      <div className="ficha-section-head">
        <h3>{title}</h3>
        {streak && streak.n >= 3 ? <strong className={`ficha-streak ${streak.win ? 'win' : 'loss'}`}>{t(streak.win ? 'player.winsInRow' : 'player.lossesInRow', { n: streak.n })}</strong> : null}
      </div>
      <dl className="ficha-figures num">
        {figure(recordText(f.wins, f.losses, t), whole(f.winrate), tone(f.winrate))}
        {figure(split, oneDecimal(f.kda, locale))}
        {figure(t('history.csPerMin'), oneDecimal(f.csm, locale))}
        {championId ? figure(
          on ? t(on.games === 1 ? 'player.onChampionOne' : 'player.onChampionIn', { champ: championId, n: on.games }) : t('player.onChampionNone', { champ: championId }),
          on ? whole(on.winrate) : '—', tone(on?.winrate ?? null),
        ) : null}
      </dl>
      <div>
        <ResultBars results={results} />
        {/* The hint stays off the bars, which have one each. */}
        <div className="ficha-legend" title={f.games > results.length ? t('history.stripRecent', { n: results.length }) : undefined}>
          <span>{t('history.stripAbove')}</span><span>{t('history.stripNewest')}</span>
        </div>
      </div>
    </section>
  );
}
