// The match the widget sample shows, with the build the app would compute for it.
import { useEffect, useMemo, useState } from 'react';
import { useService } from '../../../shared/hooks/services.tsx';
import { BuildService } from '../../builds/index.ts';
import { useMaybeGameData } from '../../database/index.ts';
import { buildForGame, type GameBuild } from '../../liveGame/index.ts';
import { sampleGame } from '../sampleMatch.ts';

export function useSampleMatch() {
  const data = useMaybeGameData();
  const builds = useService(BuildService);
  const game = useMemo(() => (data ? sampleGame(data.db) : null), [data]);
  const [model, setModel] = useState<GameBuild | null>(null);

  useEffect(() => {
    let wanted = true;
    setModel(null);
    // A database too old for the sample leaves the scene without a widget.
    if (data && game) buildForGame(builds, data, game).then((m) => { if (wanted) setModel(m); }).catch(() => {});
    return () => { wanted = false; };
  }, [builds, data, game]);

  return data && game && model ? { data, game, model } : null;
}
