// The recorder of moments over a real folder, fed one poll at a time. The test fakes the clock
// and sets it to START.
import { vi } from 'vitest';
import { MomentFiles } from '../../../src/core/history/moments/MomentFiles.ts';
import { readMoments } from '../../../src/core/history/moments/readMoments.ts';
import type { PlayingGame } from '../../../src/core/live/types.ts';
import { MomentRecorder } from '../../../src/features/liveGame/MomentRecorder.ts';
import { nodeStorage, tempDir } from '../../helpers.ts';
import { db, held, ranked } from '../../core/history/moments/games.ts';

export const START = Date.parse('2026-12-24T21:00:00Z');
export const data = { db };
const DIR = 'profiles/a/moments';

export function app(storage = nodeStorage(tempDir())) {
  const write = vi.spyOn(storage, 'write');
  const files = new MomentFiles(storage);
  files.use('profiles/a');
  const recorder = new MomentRecorder(files);
  // Operations on the folder queue up: one that deletes nothing ends after all of them.
  const settle = () => files.remove('none');
  const saved = async () => {
    await settle();
    const names = (await storage.list(DIR)).sort();
    return Promise.all(names.map(async (name) => ({ name, file: readMoments(await storage.read(`${DIR}/${name}`))! })));
  };
  // A poll at game time `t`, the wall clock moving with the game.
  const play = (t: number, items: number[], gameMode = ranked, result: string | null = null) => {
    vi.setSystemTime(START + t * 1000);
    const game: PlayingGame = { ...held(t, items), result };
    recorder.update(game, gameMode, data);
    return game;
  };
  return { storage, write, files, recorder, saved, play };
}
