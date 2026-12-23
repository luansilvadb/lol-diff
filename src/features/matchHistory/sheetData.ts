// Which account a player sheet shows, or why there is none, decided from what has been read.
import type { Rank } from '../../core/lcu/types.ts';
import type { CompactGame } from '../../core/matches/types.ts';
import type { Account } from '../../core/profiles/lastPlayedAccount.ts';
import type { MatchesState, PlayerSheetData } from './MatchHistoryService.ts';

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

export interface SheetSources {
  puuid: string | null;
  self: boolean;
  simulated: boolean;
  // Someone else's account that can be asked for.
  reachable: boolean;
  profile: Account | null;
  matches: Pick<MatchesState, 'games' | 'syncing'>;
  // The answer to that request.
  remote: { value: PlayerSheetData | null | undefined; error: unknown };
}

const ownAccount = (profile: Account, games: CompactGame[]): SheetAccount => ({
  puuid: profile.puuid, name: profile.gameName, tag: profile.tagLine, level: profile.level ?? null,
  ranks: profile.ranks ?? null, games, hidden: false,
});

// The order of the checks is the rule.
export function sheetData({ puuid, self, simulated, reachable, profile, matches, remote }: SheetSources): SheetData {
  const base = { self, simulated, account: null, missing: null };

  if (self && profile) {
    if (matches.syncing && !matches.games.length) return { ...base, missing: 'player.loading' };
    return { ...base, account: ownAccount(profile, matches.games) };
  }
  if (!puuid) return { ...base, missing: 'player.noPuuid' };
  if (!reachable) return { ...base, missing: 'player.offline' };
  if (remote.error) return { ...base, missing: 'player.failed' };
  const value = remote.value;
  if (!value) return { ...base, missing: 'player.loading' };
  return { ...base, account: { ...value, hidden: value.historyHidden } };
}
