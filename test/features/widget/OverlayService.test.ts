// The build sent to the widget: worked out once per change of the match or of the database.
import { test, vi } from 'vitest';
import assert from 'node:assert';
import type { BuildService } from '../../../src/features/builds/index.ts';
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
// A database as the widget's build reads it, told apart by its version.
const data = (version: number) => fixture<GameData>({ version, db, champ: (id: string) => db.byId[id] ?? null, bought: (ids: number[]) => ids });

async function running() {
  const live = new Store({ game: sampleGame(db), demo: false });
  const database = new Store<{ data: GameData }>({ data: data(1) });
  const asked: ((order: number[]) => void)[] = [];
  const builds = fixture<BuildService>({ build: () => new Promise((resolve) => { asked.push((order) => resolve({ order, boots: null })); }) });
  const settings = fixture<SettingsService>({ value: { language: 'en', overlay: { enabled: true, opacity: 1, scale: 1, toggleKey: 'F8', bounds: null } } });
  const service = new OverlayService(settings, fixture<LiveGameService>({ store: live }), builds,
    fixture<DatabaseService>({ store: database, get data() { return database.get().data; } }));
  sent.length = 0;
  await service.init();
  await vi.waitFor(() => assert.strictEqual(asked.length, 1));
  const order = () => (sent.at(-1) as WidgetUpdate | undefined)?.model?.fullIds;
  return { live, database, asked, order };
}

test('a new database works the build of the same match out again', async () => {
  const { live, database, asked, order } = await running();
  asked[0]([1001]);
  await vi.waitFor(() => assert.deepStrictEqual(order(), [1001]));

  // The next poll brings the same match.
  live.set({ game: { ...live.get().game! } });
  await new Promise((resolve) => setTimeout(resolve, 0));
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
