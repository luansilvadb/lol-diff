// Everything the loading screen shows about the roster: sides, lane columns, briefs, team plan,
// ally tips and the lane opponent's typical keystone. Null until the engine has answered.
import type { RosterEntry } from '../../../core/lcu/types.ts';
import { useService } from '../../../shared/hooks/services.tsx';
import { EngineService, useEngine } from '../../builds/index.ts';
import { laneColumns, loadingSides } from '../loadingModel.ts';

const pick = (p: RosterEntry) => ({ championId: p.championId, role: p.position });

export function useLoadingMatch(roster: RosterEntry[], puuid: string | null) {
  const engine = useService(EngineService);
  const sides = loadingSides(roster, puuid);
  const { me, first, second, opponent } = sides;
  // Without the player both sides count as enemies, so there is no own plan nor ally tips.
  const team = me
    ? { me: pick(me), allies: first.filter((p) => p !== me).map(pick), enemies: second.map(pick) }
    : { me: {}, allies: [], enemies: [...first, ...second].map(pick) };
  const request = { team, opponent: opponent ? pick(opponent) : null };
  const { value, error } = useEngine({
    key: `loading ${engine.depends()} ${JSON.stringify([roster, puuid])}`,
    ask: async () => ({ ...sides, lanes: laneColumns(sides), ...(await engine.loading(request)) }),
  });
  if (error) throw error;
  return value ?? null;
}
