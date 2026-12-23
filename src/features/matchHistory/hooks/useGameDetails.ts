// A listed game completed with everyone and the gold per minute (MatchHistoryService caches
// it); `loading` while the answer is on its way. Asked again after every sync: right after a
// match the client may not have it yet.
import type { CompactGame } from '../../../core/matches/types.ts';
import { useService } from '../../../shared/hooks/services.tsx';
import { useAsync } from '../../../shared/hooks/useAsync.ts';
import { MatchHistoryService } from '../MatchHistoryService.ts';

export function useGameDetails(listed: CompactGame | null, connected: boolean, lastSync: unknown) {
  const service = useService(MatchHistoryService);
  const id = listed?.id ?? null;
  const { value, error } = useAsync(() => (id === null ? Promise.resolve(null) : service.detail(id)), [id, connected, lastSync]);
  const game = value && value.id === id ? value : listed;
  const missing = !!game && (!game.full || game.gold === undefined);
  return { game, loading: missing && connected && !error };
}
