import { test } from 'vitest';
import assert from 'node:assert';
import type { ClientService } from '../../../src/features/client/index.ts';
import { ChampSelectService } from '../../../src/features/champSelect/ChampSelectService.ts';
import { Store } from '../../../src/shared/lib/Store.ts';
import { fixture } from '../../helpers.ts';

// `deducing`: what the client returns while it deduces the lanes again (null: nothing to wait for).
function setup(deducing: () => Promise<void> | null = () => null) {
  const roles: string[] = [];
  const store = new Store<{ draft: { gameId: number } | null }>({ draft: null });
  const service = new ChampSelectService(fixture<ClientService>({ store, setMyRole: (r: string) => { roles.push(r); return deducing(); } }));
  service.init();
  return { service, store, roles, state: () => service.store.get() };
}

test('the role is shared with the client', () => {
  const { service, roles } = setup();
  service.setRole('TOP');

  assert.deepStrictEqual(roles, ['MIDDLE', 'TOP']);
});

test('in champion select the role changes on screen with the lanes, to the last one chosen', async () => {
  const pending: (() => void)[] = [];
  const { service, state } = setup(() => new Promise<void>((resolve) => { pending.push(resolve); }));
  service.setRole('TOP');
  service.setRole('JUNGLE');

  assert.strictEqual(state().myRole, 'MIDDLE');
  for (const resolve of pending.reverse()) resolve();
  await new Promise((resolve) => setTimeout(resolve, 0));

  assert.strictEqual(state().myRole, 'JUNGLE');
});

test('a champion select starting hands the origin back to the client and forgets the last marks', () => {
  const { service, store, state } = setup();
  service.setSource('manual');
  service.setOpponent('Zed');
  service.setPreview('Lux');
  store.set({ draft: { gameId: 1 } });

  assert.deepStrictEqual([state().source, state().opponent, state().preview], [null, null, null]);

  service.setSource('manual');
  service.setPreview('Lux');
  store.set({ draft: { gameId: 1 } });

  assert.deepStrictEqual([state().source, state().preview], ['manual', 'Lux']);
});

test('a champion select ending forgets the counter clicked in it', () => {
  const { service, store, state } = setup();
  store.set({ draft: { gameId: 1 } });
  service.setPreview('Lux');
  store.set({ draft: null });

  assert.strictEqual(state().preview, null);
});

test('the draft by hand is set slot by slot and cleared at once', () => {
  const { service, state } = setup();
  service.setAlly(2, 'Ahri');
  service.setEnemy(0, 'Zed');
  service.setBan('ally', 0, 'Yasuo');
  service.setBan('enemy', 4, 'Lux');

  assert.deepStrictEqual([state().myTeam[2], state().theirTeam[0], state().myBans[0], state().theirBans[4]], ['Ahri', 'Zed', 'Yasuo', 'Lux']);

  service.reset();

  assert.deepStrictEqual([state().myTeam[2], state().theirBans[4]], [null, null]);
});
