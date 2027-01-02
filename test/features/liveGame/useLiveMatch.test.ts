// The Match view from one poll of the game to the next.
import { test, vi } from 'vitest';
import assert from 'node:assert';
import type { PlayingGame } from '../../../src/core/live/types.ts';
import { EngineService } from '../../../src/features/builds/index.ts';
import { DatabaseService } from '../../../src/features/database/index.ts';
import { useLiveMatch } from '../../../src/features/liveGame/hooks/useLiveMatch.ts';
import { ServiceRegistry } from '../../../src/shared/hooks/services.tsx';
import { Store } from '../../../src/shared/lib/Store.ts';
import { fixture } from '../../helpers.ts';
import { renderHook } from '../../renderHook.ts';
import { answered, fakeEngine } from '../builds/fakeEngine.ts';
import { player, playing } from './players.ts';

const answer = { role: 'MIDDLE', opponent: 0 };
const died = { enemies: [player('Zed', { dead: true })] };

async function watching() {
  const { engine, source, data } = fakeEngine();
  source.match.mockResolvedValue(answered(answer));
  const registry = new ServiceRegistry();
  registry.add(EngineService, engine);
  registry.add(DatabaseService, fixture<DatabaseService>({ store: new Store({ data }) }));
  let game = playing({ me: player('Ahri'), enemies: [player('Zed')] });
  const hook = await renderHook(() => useLiveMatch(game, false), registry);
  return {
    source,
    shown: () => hook.current!,
    poll: (change: Partial<PlayingGame>) => { game = { ...game, ...change }; return hook.rerender(); },
  };
}

test('a visible change asks again and shows the match as it is now, and a poll without one changes nothing', async () => {
  const { source, shown, poll } = await watching();
  const before = shown();
  await poll({ gameTime: 600.5 });
  assert.deepStrictEqual([shown() === before, source.match.mock.calls.length], [true, 1]);

  await poll(died);
  assert.deepStrictEqual([shown().opp?.dead, shown().data, source.match.mock.calls.length], [true, answer, 2]);
});

test('without an answer of the engine there is no build, and the rest of the match goes on', async () => {
  const silent = vi.spyOn(console, 'error').mockImplementation(() => {});
  const { source, shown, poll } = await watching();
  source.match.mockRejectedValue(new Error('no engine'));
  await poll(died);
  silent.mockRestore();

  assert.deepStrictEqual([shown().data, shown().game.enemies[0].dead], [null, true]);
});

test('an answer of another database keeps what was on screen', async () => {
  const { source, shown, poll } = await watching();
  const before = shown();
  source.match.mockResolvedValue(answered(answer, 2));
  await poll(died);

  assert.strictEqual(shown(), before);
});
