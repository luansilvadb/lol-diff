// Everything the loading screen shows about the roster: sides, lane columns and the lane opponent.
// Null until the engine has told who that is, and without a roster.
import type { RosterEntry } from '../../../core/lcu/types.ts';
import { useService } from '../../../shared/hooks/services.tsx';
import { EngineService, useEngine } from '../../builds/index.ts';
import { laneColumns, loadingQuery, loadingSides } from '../loadingModel.ts';

function loadingQuestion(engine: EngineService, roster: RosterEntry[], puuid: string | null) {
  const sides = loadingSides(roster, puuid);
  const { request, opponentAt } = loadingQuery(sides);
  return {
    key: `loading ${engine.depends()} ${JSON.stringify([roster, puuid])}`,
    ask: async () => ({ ...sides, lanes: laneColumns(sides), opponent: opponentAt((await engine.loading(request)).opponent) }),
  };
}

export function useLoadingMatch(roster: RosterEntry[] | null, puuid: string | null) {
  const engine = useService(EngineService);
  const { value, error } = useEngine(roster ? loadingQuestion(engine, roster, puuid) : null);
  if (error && !value) throw error;
  return value ?? null;
}
