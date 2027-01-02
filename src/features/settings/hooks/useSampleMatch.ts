// The match the widget sample shows, with the build the app would give in it.
import { useMemo } from 'react';
import { useService } from '../../../shared/hooks/services.tsx';
import { EngineService, useEngine } from '../../builds/index.ts';
import { useMaybeGameData } from '../../database/index.ts';
import { matchInput, onAir } from '../../liveGame/index.ts';
import { sampleGame } from '../sampleMatch.ts';

export function useSampleMatch() {
  const data = useMaybeGameData();
  const engine = useService(EngineService);
  const game = useMemo(() => (data ? sampleGame(data.db) : null), [data]);
  const { value } = useEngine(data && game ? {
    key: `sample ${engine.depends()}`,
    ask: async () => ({ version: data.version, ...onAir(game, await engine.match(matchInput(game))) }),
  } : null);
  // The answer of the database before is not the sample of this one.
  return data && game && value?.version === data.version ? { game, opp: value.opp, model: value.data } : null;
}
