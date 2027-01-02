// The build sent to the widget: asked of the engine at each poll of the match and for each database.
import { test, vi } from 'vitest';
import assert from 'node:assert';
import { StaleBase, type EngineService } from '../../../src/features/builds/index.ts';
import type { DatabaseService, GameData } from '../../../src/features/database/index.ts';
import type { LiveGameService } from '../../../src/features/liveGame/index.ts';
import { sampleGame } from '../../../src/features/settings/sampleMatch.ts';
import type { SettingsService } from '../../../src/features/settings/index.ts';
import { OverlayService } from '../../../src/features/widget/OverlayService.ts';
import type { WidgetUpdate } from '../../../src/features/widget/types.ts';
import { Store } from '../../../src/shared/lib/Store.ts';
import { fixture, loadDatabase } from '../../helpers.ts';
import { deferred } from '../../renderHook.ts';

const sent = vi.hoisted(() => [] as unknown[]);
vi.mock('../../../src/platform/index.ts', async (original) => ({
  ...(await original<object>()),
  nativeEvents: { overlayMoved: async () => () => {}, overlayMoveButton: async () => () => {} },
  registerHotkeys: async () => [],
  widgetWindow: { scale: async () => {}, place: async () => {}, apply: async () => {}, reload: async () => {} },
  windowMessages: { send: async (_window: string, _name: string, payload: unknown) => { sent.push(payload); }, listen: async () => () => {} },
}));

const db = loadDatabase();
const settled = () => new Promise((resolve) => { setTimeout(resolve, 0); });

// A match on screen with the build [1001]; the next questions are answered by the test, `back` from
// the latest.
async function running() {
  const live = new Store({ game: sampleGame(db), demo: false });
  const database = new Store({ data: fixture<GameData>({ version: 1 }) });
  const asked: ReturnType<typeof deferred<unknown>>[] = [];
  const engine = fixture<EngineService>({ match: () => { asked.push(deferred()); return asked.at(-1)!.promise; } });
  const settings = fixture<SettingsService>({ value: { language: 'en', overlay: { enabled: true, opacity: 1, scale: 1, toggleKey: 'F8', bounds: null } } });
  const service = new OverlayService(settings, fixture<LiveGameService>({ store: live }), engine,
    fixture<DatabaseService>({ store: database, get data() { return database.get().data; } }));
  const answer = (order: number[], back = 1) => { asked.at(-back)!.resolve({ fullIds: order, opponent: 0 }); return settled(); };
  await service.init();
  live.set({});
  await settled();
  await answer([1001]);
  return {
    answer, fail: (error: Error) => { asked.at(-1)!.reject(error); return settled(); },
    asked: () => asked.length,
    last: () => sent.at(-1) as WidgetUpdate,
    order: () => (sent.at(-1) as WidgetUpdate).model?.fullIds ?? null,
    // The next poll, with the lane opponent dead.
    poll: () => {
      const game = live.get().game!;
      live.set({ game: { ...game, enemies: game.enemies.map((enemy, i) => (i ? enemy : { ...enemy, dead: true })) } });
      return settled();
    },
    update: () => { database.set({ data: fixture<GameData>({ version: 2 }) }); return settled(); },
  };
}

test('each poll asks again, and the opponent sent is the one of that poll', async () => {
  const { asked, answer, last, order, poll } = await running();
  const before = asked();
  await poll();
  await answer([3006]);

  assert.deepStrictEqual([asked() - before, order(), last().opp?.dead], [1, [3006], true]);
});

test('a new database asks again, and a build asked for before it that comes later is not sent', async () => {
  const { answer, order, poll, update } = await running();
  await poll();
  await update();
  await answer([3006]);
  await answer([1002], 2);

  assert.deepStrictEqual(order(), [3006]);
});

test('an answer of another database keeps the build, and any other failure takes it away', async () => {
  const silent = vi.spyOn(console, 'error').mockImplementation(() => {});
  const { fail, order, poll } = await running();
  await poll();
  await fail(new StaleBase());
  assert.deepStrictEqual(order(), [1001]);

  await poll();
  await fail(new Error('no database'));
  assert.strictEqual(order(), null);
  silent.mockRestore();
});
