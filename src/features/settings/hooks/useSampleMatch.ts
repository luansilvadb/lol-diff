// The match the widget sample shows, with the build the app would compute for it.
import { useMemo } from 'react';
import type { MatchAnswer } from '../../../core/recommendation/generatedTypes.ts';
import { useService } from '../../../shared/hooks/services.tsx';
import { EngineService, useEngine } from '../../builds/index.ts';
import { useMaybeGameData } from '../../database/index.ts';
import { gameBuild, matchInput, type GameBuild } from '../../liveGame/index.ts';
import { sampleGame } from '../sampleMatch.ts';

export function useSampleMatch() {
  const data = useMaybeGameData();
  const engine = useService(EngineService);
  const game = useMemo(() => (data ? sampleGame(data.db) : null), [data]);
  // A database too old for the sample leaves the scene without a widget.
  const { value } = useEngine<{ version: number; model: GameBuild }>(data && game ? {
    key: `sample ${engine.depends()}`,
    ask: async (publish) => {
      const shown = (answer: MatchAnswer) => ({ version: data.version, model: gameBuild(game, answer) });
      return shown(await engine.match(matchInput(game, game.me.gold), (partial) => publish(shown(partial)), false));
    },
  } : null);
  // The answer of the database before is not the sample of this one.
  return data && game && value?.version === data.version ? { data, game, model: value.model } : null;
}
