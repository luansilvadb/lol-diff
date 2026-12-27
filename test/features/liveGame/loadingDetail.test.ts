// Who a window of the loading screen is about, as the roster changes under it.
import { test } from 'vitest';
import assert from 'node:assert';
import { detailOf, playerSubject } from '../../../src/features/liveGame/loadingDetail.ts';
import type { LoadingSides } from '../../../src/features/liveGame/loadingModel.ts';
import type { RosterEntry } from '../../../src/core/lcu/types.ts';
import { fixture } from '../../helpers.ts';

const player = (puuid: string | null, championId: string | null, team = 'CHAOS') =>
  fixture<RosterEntry>({ puuid, championId, team, position: 'MIDDLE', rank: null });

const me = player('me', 'Ahri', 'ORDER');
const enemy = player('them', 'Zed');
const bot = player(null, 'Annie');
const shown = (second: RosterEntry[] = [enemy, bot]) => fixture<LoadingSides>({ me, first: [me], second });

test('a player is shown with their side', () => {
  assert.deepStrictEqual(detailOf(shown(), playerSubject(enemy)), { player: enemy, side: 'enemy', me: false });
  assert.deepStrictEqual(detailOf(shown(), playerSubject(me)), { player: me, side: 'ally', me: true });
});

test('a player is the same with another champion, a bot only with the same one', () => {
  const later = shown([player('them', null), player(null, 'Lux')]);

  assert.strictEqual(detailOf(later, playerSubject(enemy))?.player, later.second[0]);
  assert.strictEqual(detailOf(later, playerSubject(bot)), null);
  assert.strictEqual(detailOf(shown([bot]), playerSubject(enemy)), null);
});
