// A match opened from History, drawn as the post-game screen draws the latest one: result,
// figures, gold, purchases and both teams.
import { useEffect, useRef } from 'react';
import { playerOf } from '../../../core/matches/gameRows.ts';
import { useService, useStore } from '../../../shared/hooks/services.tsx';
import { useT } from '../../../shared/i18n/useT.ts';
import { StageEmpty } from '../../../shared/ui/StageEmpty.tsx';
import { AccountService } from '../../account/index.ts';
import { ClientService } from '../../client/index.ts';
import { withoutRoles, type FoundMatch } from '../chosenMatch.ts';
import { goldViews } from '../goldViews.ts';
import { useGameDetails } from '../hooks/useGameDetails.ts';
import { MatchMinutes } from '../matchClock.ts';
import { MatchHistoryService } from '../MatchHistoryService.ts';
import { postGame } from '../postGameModel.ts';
import { PostGameArt } from './PostGameArt.tsx';
import { PostGameBuys } from './PostGameBuys.tsx';
import { PostGameChart } from './PostGameChart.tsx';
import { PostGameHead } from './PostGameHead.tsx';
import { PostGameStatus, type Missing } from './PostGameStatus.tsx';
import { PostGameTeam } from './PostGameTeam.tsx';

export function HistoryMatch({ found, onBack }: { found: FoundMatch; onBack: () => void }) {
  const t = useT();
  const service = useService(MatchHistoryService);
  const { matches } = useStore(service.store);
  const { profile } = useStore(useService(AccountService).store);
  const connected = useStore(useService(ClientService).store).lcu.connected;
  const { game: detailed, loading } = useGameDetails(found.game, connected, matches.lastSync);
  const game = detailed && withoutRoles(detailed);
  const player = game ? playerOf(game, profile?.puuid) : null;
  const match = postGame({ game, player, record: found.record });
  const back = useRef<HTMLButtonElement>(null);
  useEffect(() => {
    const button = back.current;
    const view = button?.closest('.view');
    if (view) view.scrollTop = 0;
    button?.focus({ preventScroll: true });
  }, []);

  const missing: Missing = !found.game ? 'unlisted' : loading ? 'loading' : game?.full ? null : 'partial';
  const waiting = missing === 'loading';
  return (
    // Escape goes back, as long as the focus is on this screen (the player sheet closes itself).
    <div className="pg-screen hs-detail" onKeyDown={(e) => { if (e.key === 'Escape') onBack(); }}>
      <div className="hs-detail-bar">
        <button ref={back} type="button" className="btn small" onClick={onBack}>
          <svg aria-hidden="true" width="14" height="14" viewBox="0 0 14 14" fill="none" stroke="currentColor" strokeWidth="1.8" strokeLinecap="round" strokeLinejoin="round"><path d="M9 2.5 4.5 7 9 11.5" /></svg>
          {t('history.back')}
        </button>
        <PostGameStatus missing={missing} connected={connected} syncing={matches.syncing} onSync={() => { void service.refresh(); }} />
        {found.record ? <span className="hs-soft hs-recorded">{t('history.recordedHint')}</span> : null}
      </div>
      {match ? (
        <MatchMinutes.Provider value={match.duration / 60}>
          <PostGameArt champ={match.champ} />
          <PostGameHead match={match} waiting={waiting} />
          <div className="pg-middle">
            <PostGameChart views={goldViews(game, player, found.record)} teams={match.teams} damage={!!game?.full} waiting={waiting} />
            <PostGameBuys record={found.record} />
          </div>
          <div className="pg-teams">{match.teams.map((team) => <PostGameTeam key={String(team.ally)} team={team} waiting={waiting} />)}</div>
        </MatchMinutes.Provider>
      ) : <StageEmpty title={t('history.noDetail')} />}
    </div>
  );
}
