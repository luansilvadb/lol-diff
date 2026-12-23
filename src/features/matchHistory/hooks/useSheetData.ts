// Where a player sheet's account and games come from: the account's own from what History holds
// (with or without the client), anyone else's from the client.
import { isDemoPuuid } from '../../../core/demo/players.ts';
import type { Rank } from '../../../core/lcu/types.ts';
import type { CompactGame } from '../../../core/matches/types.ts';
import { useService, useStore } from '../../../shared/hooks/services.tsx';
import { useAsync } from '../../../shared/hooks/useAsync.ts';
import { AccountService } from '../../account/index.ts';
import { ClientService } from '../../client/index.ts';
import { MatchHistoryService } from '../MatchHistoryService.ts';
import type { SheetPlayer } from '../types.ts';

export interface SheetAccount {
  puuid: string;
  name: string;
  tag: string;
  level: number | null;
  ranks: { solo: Rank | null; flex: Rank | null } | null;
  games: CompactGame[];
  hidden: boolean;
}

// The reason there is no account to show, as a translation key.
export type SheetMissing = 'player.noPuuid' | 'player.offline' | 'player.failed' | 'player.loading';

export interface SheetData { self: boolean; simulated: boolean; account: SheetAccount | null; missing: SheetMissing | null }

export function useSheetData(player: SheetPlayer): SheetData {
  const history = useService(MatchHistoryService);
  const { matches } = useStore(history.store);
  const { profile } = useStore(useService(AccountService).store);
  const connected = useStore(useService(ClientService).store).lcu.connected;
  const { puuid } = player;
  const self = !!puuid && puuid === profile?.puuid;
  const simulated = !!puuid && isDemoPuuid(puuid);
  const reachable = !!puuid && !self && (connected || simulated);
  const remote = useAsync(() => (reachable && puuid ? history.player(puuid) : Promise.resolve(null)), [puuid, reachable]);
  const base = { self, simulated, account: null, missing: null };

  if (self && profile) {
    if (matches.syncing && !matches.games.length) return { ...base, missing: 'player.loading' };
    return {
      ...base,
      account: {
        puuid: profile.puuid, name: profile.gameName, tag: profile.tagLine, level: profile.level ?? null,
        ranks: profile.ranks ?? null, games: matches.games, hidden: false,
      },
    };
  }
  if (!puuid) return { ...base, missing: 'player.noPuuid' };
  if (!reachable) return { ...base, missing: 'player.offline' };
  if (remote.error) return { ...base, missing: 'player.failed' };
  const value = remote.value;
  if (!value) return { ...base, missing: 'player.loading' };
  return { ...base, account: { ...value, hidden: value.historyHidden } };
}
