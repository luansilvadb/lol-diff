// The finished match: result and figures over the champion's art, the gold chart next to the
// purchases, and both teams. The same drawing whatever has arrived so far.
import { useService, useStore } from '../../../shared/hooks/services.tsx';
import { StageBar } from '../../../shared/ui/StageBar.tsx';
import { AccountService } from '../../account/index.ts';
import { ClientService } from '../../client/index.ts';
import { goldViews } from '../goldViews.ts';
import { useGameDetails } from '../hooks/useGameDetails.ts';
import type { LatestMatch } from '../latestMatch.ts';
import { MatchHistoryService } from '../MatchHistoryService.ts';
import { postGame } from '../postGameModel.ts';
import { OpenInHistory } from './OpenInHistory.tsx';
import { PostGameReport } from './PostGameReport.tsx';
import { PostGameStatus, type Missing } from './PostGameStatus.tsx';

export function PostGameScreen({ latest }: { latest: LatestMatch }) {
  const service = useService(MatchHistoryService);
  const { matches } = useStore(service.store);
  const { profile } = useStore(useService(AccountService).store);
  const connected = useStore(useService(ClientService).store).lcu.connected;
  const { game, player, loading } = useGameDetails(latest.game, profile?.puuid, connected, matches.lastSync);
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
      <PostGameReport match={match} views={goldViews(game, player, latest.record)} damage={!!game?.full} record={latest.record} waiting={waiting} />
    </>
  );
}
