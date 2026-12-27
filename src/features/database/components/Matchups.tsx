// The champions this one does well or badly against, as far as real matches prove it, with the gold
// that makes the difference; each opens its own page.
import type { Matchup, Matchups as Proven } from '../../../core/recommendation/generatedTypes.ts';
import { useTranslator } from '../../../shared/i18n/useT.ts';
import { cx, fmtSigned } from '../../../shared/lib/format.ts';
import { useGameData } from '../hooks/useGameData.ts';
import { ChampIcon } from './ChampIcon.tsx';

export function Matchups({ strong, weak, onOpen }: Proven & { onOpen: (id: string) => void }) {
  const { t, locale } = useTranslator();
  const data = useGameData();
  const none = <p className="cp-none">{t('champion.noMatchups')}</p>;
  if (!strong.length && !weak.length) return <section className="sup cp-card cp-nobody"><h2 className="cap">{t('champion.matchups')}</h2>{none}</section>;
  const sure = ({ measured }: Matchup) => t('champion.matchupOf', { n: measured.matches, margin: Math.round(measured.margin) });
  const column = (title: string, opponents: Matchup[]) => (
    <div>
      <h2 className="cap">{title}</h2>
      {opponents.length ? (
        <ul className="cp-matchups">
          {opponents.map((one) => (
            <li key={one.id}>
              <button type="button" title={sure(one)} onClick={() => onOpen(one.id)}>
                <ChampIcon id={one.id} />
                <span>{data.champName(one.id)}</span>
                <strong className={cx('num', one.gold < 0 && 'minus')}>{fmtSigned(one.gold, locale)}</strong>
              </button>
            </li>
          ))}
        </ul>
      ) : none}
    </div>
  );
  return (
    <section className="sup cp-card cp-versus" aria-label={t('champion.matchups')}>
      {column(t('champion.strongAgainst'), strong)}
      {column(t('champion.weakAgainst'), weak)}
      <p className="cp-none">{t('champion.matchupsHint')}</p>
    </section>
  );
}
