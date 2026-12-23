// Everything the loading screen shows about the roster: sides, lane columns, briefs, team plan,
// ally tips and the lane opponent's typical keystone.
import type { RosterEntry } from '../../../core/lcu/types.ts';
import { useService } from '../../../shared/hooks/services.tsx';
import { BuildService } from '../../builds/index.ts';
import { laneColumns, loadingSides } from '../loadingModel.ts';

const pick = (p: RosterEntry) => ({ championId: p.championId, role: p.position });

export function useLoadingMatch(roster: RosterEntry[], puuid: string | null) {
  const builds = useService(BuildService);
  const sides = loadingSides(roster, puuid);
  const { me, first, second, opponent } = sides;
  // Without the player both sides count as enemies, so there is no own plan nor ally tips.
  const notes = builds.team(me
    ? { me: pick(me), allies: first.filter((p) => p !== me).map(pick), enemies: second.map(pick) }
    : { me: {}, allies: [], enemies: [...first, ...second].map(pick) });
  const guide = builds.runes({ keystones: [], enemies: opponent ? [{ championId: opponent.championId, role: opponent.position }] : [] });
  return { ...sides, lanes: laneColumns(sides), notes, keystone: guide.enemies.find((e) => e.keystone) ?? null };
}
