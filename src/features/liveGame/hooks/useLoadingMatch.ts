// Everything the loading screen shows about the roster: sides, lane columns, briefs, team plan,
// ally tips and the lane opponent with their typical keystone. Null until the engine has answered,
// and without a roster.
import type { RosterEntry } from '../../../core/lcu/types.ts';
import { useService } from '../../../shared/hooks/services.tsx';
import { EngineService, useEngine } from '../../builds/index.ts';
import { laneColumns, loadingQuery, loadingSides } from '../loadingModel.ts';

function loadingQuestion(engine: EngineService, roster: RosterEntry[], puuid: string | null) {
  const sides = loadingSides(roster, puuid);
  const { request, opponentAt } = loadingQuery(sides);
  return {
    key: `loading ${engine.depends()} ${JSON.stringify([roster, puuid])}`,
    ask: async () => {
      const answer = await engine.loading(request);
      return { ...sides, lanes: laneColumns(sides), ...answer, opponent: opponentAt(answer.opponent) };
    },
  };
}

export function useLoadingMatch(roster: RosterEntry[] | null, puuid: string | null) {
  const engine = useService(EngineService);
  const { value, error } = useEngine(roster ? loadingQuestion(engine, roster, puuid) : null);
  if (error) throw error;
  return value ?? null;
}
