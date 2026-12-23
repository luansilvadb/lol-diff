// The match shown by the Match view. A poll that changes nothing visible keeps the shown
// snapshot (so hovering a chart is not interrupted), and the build is recomputed only when
// items, gold (by 100), levels or scores change.
import { useEffect, useRef, useState } from 'react';
import type { LiveGame, PlayingGame } from '../../../core/live/types.ts';
import { useService } from '../../../shared/hooks/services.tsx';
import { BuildService } from '../../builds/index.ts';
import { useGameData } from '../../database/index.ts';
import { buildForGame, buildInputs, isPlaying } from '../gameModel.ts';
import type { LiveData } from '../types.ts';

function viewKey(g: PlayingGame, charts: boolean) {
  return JSON.stringify([g.me.items, g.me.level, g.me.gold, g.me.abilities, g.me.runes, g.me.spells, [...g.enemies, ...g.allies].map((e) => [e.items, e.level, e.scores, e.dead, e.respawn, e.position, e.rank]),
    // The charts redraw less often, so hovering them is not interrupted every poll.
    g.objectives, (g.timeline || []).length, Math.floor(g.gameTime / (charts ? 20 : 1))]);
}

const buildKey = (g: PlayingGame) => JSON.stringify([g.me.items, g.me.hiddenBoots, g.me.level, Math.floor(g.me.gold / 100), g.me.runes?.selectedPerkIds[0], buildInputs(g)]);

export function useLiveMatch(game: LiveGame | null, charts: boolean): { game: PlayingGame; data: LiveData } | null {
  const builds = useService(BuildService);
  const data = useGameData();
  const [shown, setShown] = useState<{ game: PlayingGame; data: LiveData } | null>(null);
  const keys = useRef({ view: '', build: '' });
  useEffect(() => {
    if (!isPlaying(game)) { keys.current = { view: '', build: '' }; setShown(null); return; }
    const view = viewKey(game, charts);
    if (view === keys.current.view) return;
    keys.current.view = view;
    const bk = buildKey(game);
    if (bk === keys.current.build && shown) { setShown({ game, data: shown.data }); return; }
    keys.current.build = bk;
    let current = true;
    void buildForGame(builds, data, game).then((model) => {
      // How to use both keystones: the suggested one and the one the player took.
      const keystones = [model.build.runes?.selectedPerkIds[0], game.me.runes?.selectedPerkIds[0]];
      const guide = builds.runes({
        keystones: keystones.filter((id): id is number => !!id),
        enemies: game.enemies.map((e) => ({ championId: e.championId, role: e.position, keystone: e.keystone })),
      });
      if (current) setShown({ game, data: { ...model, guide } });
    });
    return () => { current = false; };
    // `shown` is read to reuse the last build; it must not retrigger the effect.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [game, charts, builds, data]);
  return shown;
}
