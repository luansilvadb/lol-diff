// The match shown by the Match view. A poll that changes nothing visible keeps the shown snapshot, so
// hovering a chart is not interrupted.
import type { LiveGame, PlayingGame } from '../../../core/live/types.ts';
import { useService } from '../../../shared/hooks/services.tsx';
import { EngineService, StaleBase, useEngine, type Question } from '../../builds/index.ts';
import { useGameData } from '../../database/index.ts';
import { isPlaying, matchInput, onAir, viewKey, type OnAir } from '../gameModel.ts';

interface Shown extends OnAir { game: PlayingGame }

export function useLiveMatch(game: LiveGame | null, charts: boolean): Shown | null {
  const engine = useService(EngineService);
  const { version } = useGameData();
  let question: Question<Shown> | null = null;
  if (isPlaying(game)) {
    const match = [game.me.championId, game.enemies.map((e) => e.championId), !!game.demo, viewKey(game, charts, version)];
    question = {
      key: `live ${engine.depends()} ${JSON.stringify(match)}`,
      ask: async () => {
        try {
          return { game, ...onAir(game, await engine.match(matchInput(game))) };
        } catch (error) {
          if (error instanceof StaleBase) throw error;
          console.error('[engine]', error);
          // The rest of the match goes on without a build.
          return { game, role: game.me.position, opp: null, data: null };
        }
      },
    };
  }
  return useEngine(question).value ?? null;
}
