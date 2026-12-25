// The match shown by the Match view. A poll that changes nothing visible keeps the shown
// snapshot (so hovering a chart is not interrupted); the build, and the lane opponent shown with
// it, are those of the last change of items, gold (by 100), levels, scores or database.
import { useRef } from 'react';
import type { LiveGame, PlayingGame } from '../../../core/live/types.ts';
import type { MatchAnswer } from '../../../core/recommendation/generatedTypes.ts';
import { useService } from '../../../shared/hooks/services.tsx';
import { EngineService, useEngine, type Question, type Unread } from '../../builds/index.ts';
import { useGameData } from '../../database/index.ts';
import { gameBuild, isPlaying, matchInput, type GameBuild } from '../gameModel.ts';
import { buildKey, viewKey } from '../liveKeys.ts';

interface Shown extends Unread { game: PlayingGame; data: GameBuild }

export function useLiveMatch(game: LiveGame | null, charts: boolean): Shown | null {
  const engine = useService(EngineService);
  const { version } = useGameData();
  const built = useRef<{ key: string; game: PlayingGame } | null>(null);
  let question: Question<Shown> | null = null;
  if (isPlaying(game)) {
    const build = buildKey(game, version);
    if (build !== built.current?.key) built.current = { key: build, game };
    const at = built.current.game;
    const match = [game.me.championId, game.enemies.map((e) => e.championId), !!game.demo, viewKey(game, charts, version)];
    question = {
      key: `live ${engine.depends()} ${JSON.stringify(match)}`,
      ask: async (publish, last) => {
        const shown = (answer: MatchAnswer & Unread): Shown => ({ game, data: gameBuild(at, answer), pagesUnread: answer.pagesUnread });
        return shown(await engine.match(matchInput(game, at.me.gold), (partial) => publish(shown(partial)), !!last));
      },
    };
  } else built.current = null;
  return useEngine(question).value ?? null;
}
