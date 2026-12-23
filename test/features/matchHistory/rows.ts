// Matches of one account for the History tests: ten players so team figures can be computed.
import type { CompactGame } from '../../../src/core/matches/types.ts';
import { fixture } from '../../helpers.ts';

interface Options {
  type?: string; created?: number; duration?: number; champ?: string; win?: boolean;
  k?: number; d?: number; a?: number; cs?: number; dmg?: number; teamKills?: number; full?: boolean;
}

export function game(id: number, o: Options = {}): CompactGame {
  const { type = 'solo', created = id * 1000, duration = 1800, champ = 'Ahri', win = true, k = 2, d = 1, a = 4, cs = 180, dmg = 15000, full = true } = o;
  const me = { pid: 1, puuid: 'me', champ, win, k, d, a, cs, dmg, team: 100 };
  // The rest of the team's kills in one mate.
  const mate = { pid: 2, puuid: 'mate', champ: 'Garen', win, k: (o.teamKills ?? 12) - k, d: 0, a: 0, cs: 0, dmg: 0, team: 100 };
  return fixture<CompactGame>({ id, type, created, duration, full, players: full ? [me, mate] : [me] });
}
