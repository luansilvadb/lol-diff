// In-game view: the scoreboard and tabs — the match at a glance, the build, the enemies, both
// teams as a table, charts and runes. While the game loads it points to the loading screen;
// without a match, to a simulated one.
import { isLoading } from '../../../core/navigation/stages.ts';
import { useService, useStore } from '../../../shared/hooks/services.tsx';
import { useViewState } from '../../../shared/hooks/useViewState.ts';
import { useT } from '../../../shared/i18n/useT.ts';
import { Navigator } from '../../../shared/lib/Navigator.ts';
import { useBackdrop } from '../../../shared/ui/backdrop/useBackdrop.ts';
import { EmptyScreen } from '../../../shared/ui/EmptyScreen.tsx';
import { Entrance } from '../../../shared/ui/motion/Entrance.tsx';
import { StageBar } from '../../../shared/ui/StageBar.tsx';
import { StageEmpty } from '../../../shared/ui/StageEmpty.tsx';
import { ClientService } from '../../client/index.ts';
import { MatchMinutes } from '../../matchHistory/index.ts';
import { BuildTab } from '../components/build/BuildTab.tsx';
import { ChartsTab } from '../components/charts/ChartsTab.tsx';
import { EmptyState } from '../components/EmptyState.tsx';
import { EnemiesTab } from '../components/enemies/EnemiesTab.tsx';
import { DemoStrip } from '../components/header/DemoStrip.tsx';
import { LiveTabs, TABS } from '../components/header/LiveTabs.tsx';
import { MatchHeader } from '../components/header/MatchHeader.tsx';
import { RunesTab } from '../components/runes/RunesTab.tsx';
import { SummaryTab } from '../components/summary/SummaryTab.tsx';
import { TeamsTab } from '../components/teams/TeamsTab.tsx';
import { isPlaying } from '../gameModel.ts';
import { useLiveMatch } from '../hooks/useLiveMatch.ts';
import { LiveGameService } from '../LiveGameService.ts';
import type { LiveUi } from '../types.ts';

const DEFAULT_UI: LiveUi = { tab: 'now', focus: null, sort: 'role' };

export function LiveView({ unsupported }: { unsupported: boolean }) {
  const t = useT();
  const live = useService(LiveGameService);
  const nav = useService(Navigator);
  const { game, demo } = useStore(live.store);
  const client = useStore(useService(ClientService).store);
  const [ui, setUi] = useViewState<LiveUi>('live.ui', DEFAULT_UI);
  const tab = TABS.includes(ui.tab) ? ui.tab : 'now';
  const shown = useLiveMatch(game, tab === 'charts');
  const playing = isPlaying(game);
  useBackdrop(playing ? game.me.championId : null, 'head');

  if (!shown) {
    const loading = isLoading({ phase: client.phase, supported: !unsupported, draft: false, playing, demo });
    return (
      <EmptyScreen bar={<StageBar />}>
        {/* With game data the build takes a moment: better nothing than "no match" flashing. */}
        {playing ? null : loading ? (
          <StageEmpty title={t('live.stillLoading')}>
            <button className="btn primary" onClick={() => nav.navigate('loading')}>{t('live.seeLoading')}</button>
          </StageEmpty>
        ) : <EmptyState unsupported={unsupported} onDemo={() => { if (live.startDemo()) nav.navigate('live'); }} />}
      </EmptyScreen>
    );
  }
  const { game: snapshot, role, opp, data, found } = shown;
  // The scoreboard keeps the running clock while the charts redraw less often.
  const latest = playing ? game : snapshot;
  const panel = () => {
    if (tab === 'build') return <BuildTab game={snapshot} opp={opp} data={data} found={found} />;
    if (tab === 'enemies') return <EnemiesTab game={snapshot} opp={opp} focus={ui.focus} onFocus={(focus) => setUi({ ...ui, focus })} />;
    if (tab === 'teams') return <TeamsTab game={snapshot} opponent={opp?.name ?? null} sort={ui.sort} onSort={(sort) => setUi({ ...ui, sort })} />;
    if (tab === 'charts') return <ChartsTab game={snapshot} />;
    if (tab === 'runes') return <RunesTab game={snapshot} opp={opp} data={data} found={found} />;
    return <SummaryTab game={snapshot} opp={opp} data={data} found={found} onOpponent={() => setUi({ ...ui, tab: 'enemies', focus: opp?.name ?? null })} />;
  };
  return (
    <div className="live-screen">
      <StageBar right={latest.demo ? <DemoStrip onStop={() => live.stopDemo()} /> : null} />
      <MatchHeader game={latest} role={role} />
      <LiveTabs tab={tab} onTab={(next) => setUi({ ...ui, tab: next })} />
      {/* The player sheet opened from a player here needs the clock for CS per minute. */}
      <MatchMinutes.Provider value={latest.gameTime / 60}>
        <Entrance replay={tab} items=".lv-card, .lv-strip" className={`lv-panel ${tab}`} role="tabpanel" id="live-panel" aria-labelledby={`live-tab-${tab}`}>{panel()}</Entrance>
      </MatchMinutes.Provider>
    </div>
  );
}
