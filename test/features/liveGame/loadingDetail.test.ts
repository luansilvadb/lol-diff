// What a window of the loading screen shows of what is on screen now.
import { test } from 'vitest';
import assert from 'node:assert';
import { detailOf, playerSubject, type LoadingShown } from '../../../src/features/liveGame/loadingDetail.ts';
import type { RosterEntry } from '../../../src/core/lcu/types.ts';
import { fixture } from '../../helpers.ts';

const player = (puuid: string | null, championId: string | null, team = 'CHAOS') =>
  fixture<RosterEntry>({ puuid, championId, team, position: 'MIDDLE', rank: null });

const me = player('me', 'Ahri', 'ORDER');
const enemy = player('them', 'Zed');
const bot = player(null, 'Annie');

const shown = (over: Partial<LoadingShown> = {}) => fixture<LoadingShown>({
  me, first: [me], second: [enemy, bot], opponent: enemy, keystone: { championId: 'Zed' },
  notes: { briefs: { Zed: 'brief of Zed' }, composition: { allies: 'plan', enemies: null }, allyTips: ['tip'] },
  ...over,
});

test('a player is shown with their side, brief and, for the lane opponent, keystone', () => {
  assert.deepStrictEqual(detailOf(shown(), playerSubject(enemy)), {
    kind: 'player', player: enemy, side: 'enemy', me: false, brief: 'brief of Zed', watch: { championId: 'Zed' },
  });
  assert.deepStrictEqual(detailOf(shown(), playerSubject(me)), { kind: 'player', player: me, side: 'ally', me: true, brief: null, watch: null });
});

test('a player is the same with another champion, a bot only with the same one', () => {
  const later = shown({ second: [player('them', null), player(null, 'Lux')], opponent: null });

  assert.deepStrictEqual(detailOf(later, playerSubject(enemy)), {
    kind: 'player', player: later.second[0], side: 'enemy', me: false, brief: null, watch: null,
  });
  assert.strictEqual(detailOf(later, playerSubject(bot)), null);
  assert.strictEqual(detailOf(shown({ second: [bot] }), playerSubject(enemy)), null);
});

test('the notes are shown while there is something to show of them', () => {
  assert.deepStrictEqual(detailOf(shown(), { kind: 'plan' }), { kind: 'plan', composition: { allies: 'plan', enemies: null } });
  assert.deepStrictEqual(detailOf(shown(), { kind: 'tips' }), { kind: 'tips', allies: ['tip'] });
  assert.deepStrictEqual(detailOf(shown(), { kind: 'keystone', championId: 'Zed' }), { kind: 'keystone', entry: { championId: 'Zed' } });

  const none = shown({ keystone: null, notes: fixture({ briefs: {}, composition: { allies: null, enemies: null }, allyTips: [] }) });
  for (const subject of [{ kind: 'plan' }, { kind: 'tips' }, { kind: 'keystone', championId: 'Zed' }] as const) {
    assert.strictEqual(detailOf(none, subject), null);
    assert.strictEqual(detailOf(shown({ me: null }), subject), null);
  }
  assert.strictEqual(detailOf(shown(), { kind: 'keystone', championId: 'Lux' }), null);
});
