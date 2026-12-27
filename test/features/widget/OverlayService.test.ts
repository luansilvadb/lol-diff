// The build sent to the widget: asked of the engine once per change of the match or of the
// database.
import { test, vi } from 'vitest';
import assert from 'node:assert';
import type { EngineService, MatchInput } from '../../../src/features/builds/index.ts';
import type { DatabaseService, GameData } from '../../../src/features/database/index.ts';
import type { LiveGameService } from '../../../src/features/liveGame/index.ts';
import { sampleGame } from '../../../src/features/settings/sampleMatch.ts';
import type { SettingsService } from '../../../src/features/settings/index.ts';
import { OverlayService } from '../../../src/features/widget/OverlayService.ts';
import type { WidgetUpdate } from '../../../src/features/widget/types.ts';
import { Store } from '../../../src/shared/lib/Store.ts';
import { fixture, loadDatabase } from '../../helpers.ts';

const sent = vi.hoisted(() => [] as unknown[]);
vi.mock('../../../src/platform/index.ts', async (original) => ({
  ...(await original<object>()),
  nativeEvents: { overlayMoved: async () => () => {}, overlayMoveButton: async () => () => {} },
  registerHotkeys: async () => [],
  widgetWindow: { scale: async () => {}, place: async () => {}, apply: async () => {}, reload: async () => {} },
  windowMessages: { send: async (_window: string, _name: string, payload: unknown) => { sent.push(payload); }, listen: async () => () => {} },
}));

const db = loadDatabase();
const data = (version: number) => fixture<GameData>({ version });

async function running() {
  const live = new Store({ game: sampleGame(db), demo: false });
  const database = new Store<{ data: GameData }>({ data: data(1) });
  const asked: ((order: number[]) => void)[] = [];
  const failures: ((error: Error) => void)[] = [];
  const inputs: MatchInput[] = [];
  const engine = fixture<EngineService>({
    match: (input: MatchInput) => new Promise((resolve, reject) => {
      inputs.push(input);
      failures.push(reject);
      asked.push((order) => resolve({ fullIds: order, opponent: 0, items: { progress: 'whole', failed: false } }));
    }),
  });
  const settings = fixture<SettingsService>({ value: { language: 'en', overlay: { enabled: true, opacity: 1, scale: 1, toggleKey: 'F8', bounds: null } } });
  const service = new OverlayService(settings, fixture<LiveGameService>({ store: live }), engine,
    fixture<DatabaseService>({ store: database, get data() { return database.get().data; } }));
  sent.length = 0;
  await service.init();
  await vi.waitFor(() => assert.strictEqual(asked.length, 1));
  const order = () => (sent.at(-1) as WidgetUpdate | undefined)?.model?.fullIds;
  // The next poll of the same match, with something about the player changed.
  const poll = (me: object = {}) => {
    const game = live.get().game!;
    live.set({ game: { ...game, me: { ...game.me!, ...me } } });
    return new Promise((resolve) => setTimeout(resolve, 0));
  };
  // The next poll, with the lane opponent dead.
  const kill = () => {
    const game = live.get().game!;
    live.set({ game: { ...game, enemies: game.enemies.map((enemy, i) => (i ? enemy : { ...enemy, dead: true, respawn: 23 })) } });
    return new Promise((resolve) => setTimeout(resolve, 0));
  };
  return { database, asked, failures, inputs, order, poll, kill, me: () => live.get().game!.me! };
}

test('a new database works the build of the same match out again', async () => {
  const { database, asked, order, poll } = await running();
  asked[0]([1001]);
  await vi.waitFor(() => assert.deepStrictEqual(order(), [1001]));

  // The next poll brings the same match.
  await poll();
  assert.strictEqual(asked.length, 1);

  database.set({ data: data(2) });
  await vi.waitFor(() => assert.strictEqual(asked.length, 2));
  asked[1]([3006]);
  await vi.waitFor(() => assert.deepStrictEqual(order(), [3006]));
});

test('a build of the old database that finishes late is not sent', async () => {
  const { database, asked, order } = await running();
  database.set({ data: data(2) });
  await vi.waitFor(() => assert.strictEqual(asked.length, 2));
  asked[1]([3006]);
  await vi.waitFor(() => assert.deepStrictEqual(order(), [3006]));

  asked[0]([1001]);
  await new Promise((resolve) => setTimeout(resolve, 0));
  assert.deepStrictEqual(order(), [3006]);
});

test('a point spent asks again, with the gold the build was worked out with', async () => {
  const { asked, inputs, order, poll, me } = await running();
  asked[0]([1001]);
  await vi.waitFor(() => assert.deepStrictEqual(order(), [1001]));
  const gold = me().gold - (me().gold % 50);

  await poll({ gold: gold + 1 });
  await poll({ gold: gold + 1, abilities: { Q: 5 } });

  assert.strictEqual(asked.length, 2);
  assert.strictEqual(inputs[1].buildGold, inputs[0].buildGold);
  assert.deepStrictEqual([inputs[1].me.gold, inputs[1].me.abilities], [gold + 1, { Q: 5 }]);
});

test('the opponent sent is the one of the last poll, with no build asked for again', async () => {
  const { asked, order, kill } = await running();
  asked[0]([1001]);
  await vi.waitFor(() => assert.deepStrictEqual(order(), [1001]));

  await kill();
  const { opp } = sent.at(-1) as WidgetUpdate;
  assert.deepStrictEqual([asked.length, opp?.dead, opp?.respawn, order()], [1, true, 23, [1001]]);
});

test('rule 3: without an answer the widget says so, with no build in its place, and the next poll asks again', async () => {
  const { asked, failures, order, poll, me } = await running();
  asked[0]([1001]);
  await vi.waitFor(() => assert.deepStrictEqual(order(), [1001]));
  const silent = vi.spyOn(console, 'error').mockImplementation(() => {});

  await poll({ level: me().level + 1 });
  failures[1](new Error('no database'));
  await new Promise((resolve) => setTimeout(resolve, 0));
  const { model, found } = sent.at(-1) as WidgetUpdate;
  assert.deepStrictEqual([model, found.failed], [null, true]);

  await poll();
  assert.strictEqual(asked.length, 3);
  silent.mockRestore();
});
