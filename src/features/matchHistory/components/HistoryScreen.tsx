// History of the logged-in account: the games with their figures, performance over time, the
// champions and what the app recorded itself; or one match opened from a list.
import { useState } from 'react';
import { useService, useStore } from '../../../shared/hooks/services.tsx';
import { useViewState } from '../../../shared/hooks/useViewState.ts';
import { useBackdrop } from '../../../shared/ui/backdrop/useBackdrop.ts';
import { Entrance } from '../../../shared/ui/motion/Entrance.tsx';
import { AccountService } from '../../account/index.ts';
import { findMatch } from '../chosenMatch.ts';
import { championLines } from '../figures.ts';
import { accountRows, DEFAULT_FILTERS, type MatchFilters } from '../matchList.ts';
import { MatchHistoryService } from '../MatchHistoryService.ts';
import { HISTORY_TABS, type HistoryTab } from '../types.ts';
import { ChampionsTab } from './ChampionsTab.tsx';
import { HistoryEmpty } from './HistoryEmpty.tsx';
import { HistoryHead } from './HistoryHead.tsx';
import { HistoryMatch } from './HistoryMatch.tsx';
import { HistoryTabs } from './HistoryTabs.tsx';
import { LearningTab } from './LearningTab.tsx';
import { MatchesTab } from './MatchesTab.tsx';
import { PerformanceTab } from './PerformanceTab.tsx';

export function HistoryScreen() {
  const [savedTab, setTab] = useViewState<HistoryTab>('history.tab', 'matches');
  const [filters, setFilters] = useViewState<MatchFilters>('history.filters', DEFAULT_FILTERS);
  const [chosen, setChosen] = useViewState<string | null>('history.match', null);
  const [focusId, setFocusId] = useState<string | null>(null);
  const { matches, history } = useStore(useService(MatchHistoryService).store);
  const { profile } = useStore(useService(AccountService).store);
  const found = findMatch(chosen, matches.games, history);
  const tab = HISTORY_TABS.includes(savedTab) ? savedTab : 'matches';
  // The art of the champion the list is about; an opened match has its own.
  const champion = filters.champ ?? championLines(accountRows(matches.games, profile?.puuid))[0]?.id;
  useBackdrop(found ? null : champion, 'atmosphere');

  if (found) return <HistoryMatch key={chosen} found={found} onBack={() => { setFocusId(chosen); setChosen(null); }} />;
  const empty = !profile || (!matches.games.length && !history.length);
  // The control that leads to another view goes away with this one, so its tab takes the focus.
  const goTo = (next: HistoryTab) => {
    setTab(next);
    requestAnimationFrame(() => document.getElementById(`history-tab-${next}`)?.focus({ preventScroll: true }));
  };
  const content = () => {
    if (tab === 'overview') return <PerformanceTab />;
    if (tab === 'champions') return <ChampionsTab onChampion={(champ) => { setFilters({ ...filters, champ, type: 'all' }); goTo('matches'); }} />;
    if (tab === 'learning') return <LearningTab onOpen={setChosen} focusId={focusId} />;
    return <MatchesTab filters={filters} onFilters={setFilters} onOpen={setChosen} onAllChampions={() => goTo('champions')} focusId={focusId} />;
  };
  return (
    <div className="hs-screen">
      <HistoryHead tabs={empty ? null : <HistoryTabs tab={tab} onTab={setTab} />} />
      {empty ? <HistoryEmpty /> : (
        <Entrance replay={tab} items=".hs-summary, .hs-panel, .hs-box" className="hs-body" id="history-panel" role="tabpanel" aria-labelledby={`history-tab-${tab}`}>{content()}</Entrance>
      )}
    </div>
  );
}
