// Results per champion, ordered by any column; a champion shows its games in the list.
import { useService, useStore } from '../../../shared/hooks/services.tsx';
import { useViewState } from '../../../shared/hooks/useViewState.ts';
import { useT } from '../../../shared/i18n/useT.ts';
import { SortMark } from '../../../shared/ui/SortMark.tsx';
import { AccountService } from '../../account/index.ts';
import { useGameData } from '../../database/index.ts';
import { CHAMPION_COLUMNS, DEFAULT_SORT, nextSort, sortChampions, type ChampionColumn, type ChampionSort } from '../championSort.ts';
import { championLines } from '../figures.ts';
import { accountRows } from '../matchList.ts';
import { MatchHistoryService } from '../MatchHistoryService.ts';
import { ChampionLineRow } from './ChampionLineRow.tsx';

const LABELS: Record<ChampionColumn, string> = {
  champion: 'history.champion', games: 'history.games', winrate: 'player.winrate', kda: 'history.kda',
  csm: 'player.csm', dpm: 'history.dpm', kp: 'history.kp',
};

export function ChampionsTab({ onChampion }: { onChampion: (id: string) => void }) {
  const t = useT();
  const data = useGameData();
  const { matches } = useStore(useService(MatchHistoryService).store);
  const puuid = useStore(useService(AccountService).store).profile?.puuid;
  const [sort, setSort] = useViewState<ChampionSort>('history.champions', DEFAULT_SORT);
  const lines = sortChampions(championLines(accountRows(matches.games, puuid)), sort, (id) => data.champName(id));
  if (!lines.length) return <p className="sup hs-box">{t('history.noGames')}</p>;
  return (
    <div className="sup hs-panel hs-scroll" tabIndex={0}>
      <table className="hs-table num">
        <thead>
          <tr>
            {CHAMPION_COLUMNS.map((column) => (
              <th key={column} scope="col" aria-sort={sort.column === column ? (sort.descending ? 'descending' : 'ascending') : undefined}>
                <button type="button" onClick={() => setSort(nextSort(sort, column))}>
                  {t(LABELS[column])}{sort.column === column ? <SortMark descending={sort.descending} /> : null}
                </button>
              </th>
            ))}
          </tr>
        </thead>
        <tbody>{lines.map((line, i) => <ChampionLineRow key={line.id} line={line} place={i} onOpen={onChampion} />)}</tbody>
      </table>
    </div>
  );
}
