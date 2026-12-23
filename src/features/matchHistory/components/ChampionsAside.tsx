// The account's most played champions; one of them filters the list and the figures above it.
import { useT } from '../../../shared/i18n/useT.ts';
import { ChampIcon, useGameData } from '../../database/index.ts';
import { sideChampions, type ChampionLine } from '../figures.ts';
import { count, whole } from '../historyText.ts';

const SHOWN = 4;

interface Props { lines: ChampionLine[]; chosen: string | null; onChoose: (id: string | null) => void; onAll: () => void }

export function ChampionsAside({ lines, chosen, onChoose, onAll }: Props) {
  const t = useT();
  const data = useGameData();
  return (
    <section className="sup hs-box hs-champs" aria-label={t('history.byChampion')}>
      <div className="hs-box-head">
        <h2>{t('history.byChampion')}</h2>
        {lines.length > SHOWN ? <button type="button" className="hs-link" onClick={onAll}>{t('history.seeAll')}</button> : null}
      </div>
      {sideChampions(lines, chosen, SHOWN).map((c) => (
        <button key={c.id} type="button" className="hs-champ" aria-pressed={chosen === c.id} onClick={() => onChoose(chosen === c.id ? null : c.id)}>
          <span className="hs-face" aria-hidden="true"><ChampIcon id={c.id} /></span>
          <span className="hs-cell">
            <strong>{data.champName(c.id)}</strong>
            <span className="num">{count(c.games, 'history.gamesOne', 'history.gamesMany', t)}</span>
          </span>
          <strong className="cap num hs-rate">{whole(c.winrate)}</strong>
        </button>
      ))}
    </section>
  );
}
