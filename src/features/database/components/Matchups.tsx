// The champions this one is strong or weak against; each opens its own page.
import { useT } from '../../../shared/i18n/useT.ts';
import { useGameData } from '../hooks/useGameData.ts';
import { ChampIcon } from './ChampIcon.tsx';

interface Props { strong: string[]; weak: string[]; onOpen: (id: string) => void }

export function Matchups({ strong, weak, onOpen }: Props) {
  const t = useT();
  const data = useGameData();
  const column = (title: string, ids: string[]) => (
    <div>
      <h2 className="cap">{title}</h2>
      {ids.length ? (
        <ul className="cp-matchups">
          {ids.map((id) => (
            <li key={id}>
              <button type="button" onClick={() => onOpen(id)}>
                <ChampIcon id={id} />
                <span>{data.champName(id)}</span>
              </button>
            </li>
          ))}
        </ul>
      ) : <p className="cp-none">{t('champion.noMatchups')}</p>}
    </div>
  );
  return (
    <section className="sup cp-card cp-versus" aria-label={t('champion.matchups')}>
      {column(t('champion.strongAgainst'), strong)}
      {column(t('champion.weakAgainst'), weak)}
    </section>
  );
}
