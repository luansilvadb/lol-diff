// The match shown by the Match view. A poll that changes nothing visible keeps the shown
// snapshot (so hovering a chart is not interrupted). The build is worked out with the gold of the
// last change of what it depends on (`buildKey`); all else, the lane opponent too, is of this poll.
import { useRef } from 'react';
import type { LiveGame, PlayingGame } from '../../../core/live/types.ts';
import type { MatchAnswer } from '../../../core/recommendation/generatedTypes.ts';
import { useService } from '../../../shared/hooks/services.tsx';
import { EngineService, StaleBase, useEngine, type Question } from '../../builds/index.ts';
import { useGameData } from '../../database/index.ts';
import { enemyNow, isPlaying, matchInput, NO_BUILD, onAir, type OnAir } from '../gameModel.ts';
import { buildKey, viewKey } from '../liveKeys.ts';

interface Shown extends OnAir { game: PlayingGame }

export function useLiveMatch(game: LiveGame | null, charts: boolean): Shown | null {
  const engine = useService(EngineService);
  const { version } = useGameData();
  const built = useRef<{ key: string; gold: number } | null>(null);
  let question: Question<Shown> | null = null;
  if (isPlaying(game)) {
    const build = buildKey(game, version);
    if (build !== built.current?.key) built.current = { key: build, gold: game.me.gold };
    const { gold } = built.current;
    const match = [game.me.championId, game.enemies.map((e) => e.championId), !!game.demo, viewKey(game, charts, version)];
    question = {
      key: `live ${engine.depends()} ${JSON.stringify(match)}`,
      failed: ({ found }) => found.failed,
      ask: async (publish, last) => {
        // The build of another champion is of another match.
        const before = last?.game.me.championId === game.me.championId ? last : null;
        const shown = (answer: MatchAnswer): Shown => ({ game, ...onAir(game, answer, before) });
        try {
          return shown(await engine.match(matchInput(game, gold), (partial) => publish(shown(partial))));
        } catch (error) {
          if (error instanceof StaleBase) throw error;
          console.error('[engine]', error);
          return { game, ...NO_BUILD, role: game.me.position, opp: enemyNow(game, before?.opp ?? null) };
        }
      },
    };
  } else built.current = null;
  return useEngine(question).value ?? null;
}
