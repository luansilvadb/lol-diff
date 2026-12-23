import { test } from 'vitest';
import assert from 'node:assert';
import type { ClientService } from '../../../src/features/client/index.ts';
import { ChampSelectService } from '../../../src/features/champSelect/ChampSelectService.ts';
import { Store } from '../../../src/shared/lib/Store.ts';
import { fixture } from '../../helpers.ts';

function setup() {
  const roles: string[] = [];
  const store = new Store<{ draft: { gameId: number } | null }>({ draft: null });
  const service = new ChampSelectService(fixture<ClientService>({ store, setMyRole: (r: string) => roles.push(r) }));
  service.init();
  return { service, store, roles, state: () => service.store.get() };
}

test('the role is shared with the client', () => {
  const { service, roles } = setup();
  service.setRole('TOP');

  assert.deepStrictEqual(roles, ['MIDDLE', 'TOP']);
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
