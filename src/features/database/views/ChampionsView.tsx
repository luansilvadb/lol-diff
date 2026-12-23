// Champion database: the player's pool, then every champion, searchable and filtered by role
// and class.
import { useService, useStore } from '../../../shared/hooks/services.tsx';
import { useViewState } from '../../../shared/hooks/useViewState.ts';
import { Navigator } from '../../../shared/lib/Navigator.ts';
import { BuildService } from '../../builds/index.ts';
import { MatchHistoryService } from '../../matchHistory/index.ts';
import { SettingsService } from '../../settings/index.ts';
import { ChampionFilters } from '../components/ChampionFilters.tsx';
import { ChampionGrid } from '../components/ChampionGrid.tsx';
import { LibraryBar } from '../components/LibraryBar.tsx';
import { PoolCards } from '../components/PoolCards.tsx';
import { useGameData } from '../hooks/useGameData.ts';
import { filterChampions, isFiltered, poolCards, type ChampionFilter } from '../libraryModel.ts';

export function ChampionsView() {
  const data = useGameData();
  const nav = useService(Navigator);
  const builds = useService(BuildService);
  const history = useService(MatchHistoryService);
  const { pool } = useStore(useService(SettingsService).store).settings;
  useStore(history.store);
  const [filter, setFilter] = useViewState<ChampionFilter>('champions.filters', { query: '', role: null, tag: null });
  const filtered = isFiltered(filter);
  const cards = filtered ? [] : poolCards(pool, history.learnFrom()).filter((card) => data.champ(card.id));
  // Picked from the Library, a champion starts without the opponent of an earlier draft.
  const open = (id: string) => {
    builds.setTarget({ championId: id, enemyId: null, role: data.champ(id)?.positions[0] ?? null });
    nav.navigate('champion', { id });
  };
  return (
    <div className="lib">
      <LibraryBar section="champions" query={filter.query} autoFocus onQuery={(query) => setFilter({ ...filter, query })} />
      <ChampionFilters filter={filter} onChange={setFilter} />
      <div className="lib-scroll">
        <PoolCards cards={cards} onOpen={open} />
        <ChampionGrid list={filterChampions(data.champions, filter)} filtered={filtered} replay={`${filter.role}-${filter.tag}`} onOpen={open} />
      </div>
    </div>
  );
}
