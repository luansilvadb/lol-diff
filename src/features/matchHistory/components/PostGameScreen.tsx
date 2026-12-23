// The finished match: result and figures over the champion's art, the gold chart next to the
// purchases, and both teams. The same drawing whatever has arrived so far.
import { playerOf } from '../../../core/matches/gameRows.ts';
import { useService, useStore } from '../../../shared/hooks/services.tsx';
import { StageBar } from '../../../shared/ui/StageBar.tsx';
import { AccountService } from '../../account/index.ts';
import { ClientService } from '../../client/index.ts';
import { goldViews } from '../goldViews.ts';
import { useGameDetails } from '../hooks/useGameDetails.ts';
import type { LatestMatch } from '../latestMatch.ts';
import { MatchMinutes } from '../matchClock.ts';
import { MatchHistoryService } from '../MatchHistoryService.ts';
import { postGame } from '../postGameModel.ts';
import { OpenInHistory } from './OpenInHistory.tsx';
import { PostGameArt } from './PostGameArt.tsx';
import { PostGameBuys } from './PostGameBuys.tsx';
import { PostGameChart } from './PostGameChart.tsx';
import { PostGameHead } from './PostGameHead.tsx';
import { PostGameStatus, type Missing } from './PostGameStatus.tsx';
import { PostGameTeam } from './PostGameTeam.tsx';

export function PostGameScreen({ latest }: { latest: LatestMatch }) {
  const service = useService(MatchHistoryService);
  const { matches } = useStore(service.store);
  const { profile } = useStore(useService(AccountService).store);
  const connected = useStore(useService(ClientService).store).lcu.connected;
  const { game, loading } = useGameDetails(latest.game, connected, matches.lastSync);
  const player = game ? playerOf(game, profile?.puuid) ?? latest.player : null;
  const match = postGame({ game, player, record: latest.record });
  if (!match) return <StageBar />;

  const missing: Missing = !latest.game ? (latest.pending ? 'waiting' : 'unlisted')
    : loading ? 'loading' : game?.full ? null : 'partial';
  // Whether the rest is still expected: its places are then held.
  const waiting = missing === 'loading' || missing === 'waiting';
  return (
    <>
      <StageBar left={<PostGameStatus missing={missing} connected={connected} syncing={matches.syncing} onSync={() => { void service.refresh(); }} />}
        right={<OpenInHistory gameId={latest.game?.id ?? null} />} />
      <PostGameArt champ={match.champ} />
      <PostGameHead match={match} waiting={waiting} />
      <div className="pg-middle">
        <PostGameChart views={goldViews(game, player, latest.record)} teams={match.teams} damage={!!game?.full} waiting={waiting} />
        <PostGameBuys record={latest.record} />
      </div>
      {/* The player sheet opened from a row needs the length of the match. */}
      <MatchMinutes.Provider value={match.duration / 60}>
        <div className="pg-teams">{match.teams.map((team) => <PostGameTeam key={String(team.ally)} team={team} waiting={waiting} />)}</div>
      </MatchMinutes.Provider>
    </>
  );
}
