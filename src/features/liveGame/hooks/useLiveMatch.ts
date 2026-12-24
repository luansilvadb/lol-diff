// The match shown by the Match view. A poll that changes nothing visible keeps the shown
// snapshot (so hovering a chart is not interrupted), and the build is recomputed only when
// items, gold (by 100), levels or scores change, or the database does.
import { useEffect, useRef, useState } from 'react';
import type { LiveGame, PlayingGame } from '../../../core/live/types.ts';
import { useService } from '../../../shared/hooks/services.tsx';
import { BuildService } from '../../builds/index.ts';
import { useGameData } from '../../database/index.ts';
import { buildForGame, isPlaying } from '../gameModel.ts';
import { buildKey, viewKey } from '../liveKeys.ts';
import type { LiveData } from '../types.ts';

export function useLiveMatch(game: LiveGame | null, charts: boolean): { game: PlayingGame; data: LiveData } | null {
  const builds = useService(BuildService);
  const data = useGameData();
  const [shown, setShown] = useState<{ game: PlayingGame; data: LiveData } | null>(null);
  const keys = useRef({ view: '', build: '' });
  // Only a newer build drops the one being worked out: a poll that changes nothing must not.
  const latest = useRef(0);
  useEffect(() => {
    if (!isPlaying(game)) { keys.current = { view: '', build: '' }; latest.current++; setShown(null); return; }
    const view = viewKey(game, charts, data.version);
    if (view === keys.current.view) return;
    keys.current.view = view;
    const bk = buildKey(game, data.version);
    if (bk === keys.current.build && shown) { setShown({ game, data: shown.data }); return; }
    keys.current.build = bk;
    const run = ++latest.current;
    void buildForGame(builds, data, game).then((model) => {
      // How to use both keystones: the suggested one and the one the player took.
      const keystones = [model.build.runes?.selectedPerkIds[0], game.me.runes?.selectedPerkIds[0]];
      const guide = builds.runes({
        keystones: keystones.filter((id): id is number => !!id),
        enemies: game.enemies.map((e) => ({ championId: e.championId, role: e.position, keystone: e.keystone })),
      });
      if (run === latest.current) setShown({ game, data: { ...model, guide } });
    });
    // `shown` is read to reuse the last build; it must not retrigger the effect.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [game, charts, builds, data]);
  return shown;
}
