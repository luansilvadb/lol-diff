// Both teams in one table with their totals, ordered by lane, KDA, CS or item gold.
import type { PlayingGame } from '../../../../core/live/types.ts';
import { useT, useTranslator } from '../../../../shared/i18n/useT.ts';
import { fmtNum, shortKda } from '../../format.ts';
import { sortPlayers, teamTotals } from '../../teamSort.ts';
import type { TeamSort } from '../../types.ts';
import { PlayerRow } from './PlayerRow.tsx';
import { SortHead } from './SortHead.tsx';

interface Props { game: PlayingGame; opponent: string | null; sort: TeamSort; onSort: (sort: TeamSort) => void }

export function TeamsTab({ game, opponent, sort, onSort }: Props) {
  const t = useT();
  const { locale } = useTranslator();
  const maxGold = Math.max(1, ...[...game.allies, ...game.enemies].map((p) => p.itemGold)) / 0.9;
  const head = (column: TeamSort, label: string) => <SortHead column={column} label={label} sort={sort} onSort={onSort} />;
  const teams = [{ ally: true, players: game.allies }, { ally: false, players: game.enemies }];
  return (
    <section className="sup lv-card lv-times">
      <table className="num">
        <thead>
          <tr>
            <th scope="col">{t('live.colPlayer')}</th>{head('role', t('live.colRole'))}<th scope="col">{t('live.colRank')}</th>
            {head('kda', 'K/D/A')}{head('cs', t('live.cs'))}{head('gold', t('live.itemGold'))}
            <th scope="col">{t('live.vision')}</th><th scope="col">{t('live.colItems')}</th>
          </tr>
        </thead>
        {teams.map(({ ally, players }) => {
          const totals = teamTotals(players);
          return (
            <tbody key={String(ally)}>
                <tr className={`lv-group ${ally ? 'ally' : 'enemy'}`}>
                  <th scope="rowgroup" colSpan={3}>{t(ally ? 'draft.allies' : 'draft.enemies')}</th>
                  {players.length ? (
                    <><td>{shortKda(totals)}</td><td>{fmtNum(locale, totals.creepScore)}</td><td>{fmtNum(locale, totals.itemGold)}</td><td colSpan={2} /></>
                  ) : <td colSpan={5} className="lv-note">{t('live.noEnemies')}</td>}
                </tr>
                {sortPlayers(players, sort).map((p, i) => (
                  <PlayerRow key={p.name} player={p} place={i} ally={ally} gameTime={game.gameTime} maxGold={maxGold}
                    who={p.name === game.me.name ? 'me' : p.name === opponent ? 'opponent' : ''} />
                ))}
            </tbody>
          );
        })}
      </table>
    </section>
  );
}
