// A listed game as the match screens draw it: completed with everyone and the gold per minute
// (MatchHistoryService caches it), without lanes in the modes that have none, and with the
// account's player in it. `loading` while the answer is on its way. Asked again after every sync:
// right after a match the client may not have it yet.
import { playerOf } from '../../../core/matches/gameRows.ts';
import type { CompactGame } from '../../../core/matches/types.ts';
import { useService } from '../../../shared/hooks/services.tsx';
import { useAsync } from '../../../shared/hooks/useAsync.ts';
import { withoutRoles } from '../chosenMatch.ts';
import { MatchHistoryService } from '../MatchHistoryService.ts';

export function useGameDetails(listed: CompactGame | null, puuid: string | null | undefined, connected: boolean, lastSync: unknown) {
  const service = useService(MatchHistoryService);
  const id = listed?.id ?? null;
  const { value, error } = useAsync(() => (id === null ? Promise.resolve(null) : service.detail(id)), [id, connected, lastSync]);
  const found = value && value.id === id ? value : listed;
  const game = found && withoutRoles(found);
  // The list entry has the account's player alone: the one to fall back to.
  const player = game ? playerOf(game, puuid) ?? (listed ? playerOf(withoutRoles(listed), puuid) : null) : null;
  const missing = !!game && (!game.full || game.gold === undefined);
  return { game, player, loading: missing && connected && !error };
}
