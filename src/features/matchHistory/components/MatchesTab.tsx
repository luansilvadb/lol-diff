// The screen History opens on: the figures, the list of games and, beside it, the champions and
// the play style.
import { useService, useStore } from '../../../shared/hooks/services.tsx';
import { AccountService } from '../../account/index.ts';
import { useGameData } from '../../database/index.ts';
import { championLines } from '../figures.ts';
import { accountRows, buildMatchList, type MatchFilters } from '../matchList.ts';
import { MatchHistoryService } from '../MatchHistoryService.ts';
import { ChampionsAside } from './ChampionsAside.tsx';
import { HistorySummary } from './HistorySummary.tsx';
import { MatchPanel } from './MatchPanel.tsx';
import { StyleAside } from './StyleAside.tsx';

interface Props {
  filters: MatchFilters;
  onFilters: (filters: MatchFilters) => void;
  onOpen: (id: string) => void;
  onAllChampions: () => void;
  focusId: string | null;
}

export function MatchesTab({ filters, onFilters, onOpen, onAllChampions, focusId }: Props) {
  const data = useGameData();
  const { matches, history } = useStore(useService(MatchHistoryService).store);
  const puuid = useStore(useService(AccountService).store).profile?.puuid;
  const list = buildMatchList(matches.games, puuid, filters, (id) => data.champName(id));
  return (
    <>
      <HistorySummary rows={list.rows} />
      <div className="hs-grid">
        <MatchPanel list={list} filters={filters} onFilters={onFilters} onOpen={onOpen} focusId={focusId}
          recorded={new Set(history.map((h) => String(h.id)))} />
        <aside className="hs-aside">
          <ChampionsAside lines={championLines(accountRows(matches.games, puuid))} chosen={filters.champ}
            onChoose={(champ) => onFilters({ ...filters, champ })} onAll={onAllChampions} />
          <StyleAside traits={matches.analysis?.traits ?? []} />
        </aside>
      </div>
    </>
  );
}
