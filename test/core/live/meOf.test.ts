// What the active player block adds to the local player's entry.
import { test } from 'vitest';
import assert from 'node:assert';
import { fixture } from '../../helpers.ts';
import { meOf } from '../../../src/core/live/meOf.ts';
import type { LivePlayer } from '../../../src/core/live/types.ts';

const player = fixture<LivePlayer>({ name: 'Me#1' });

test('gold, rune page, stats and ability levels are added to the player', () => {
  const me = meOf(player, {
    currentGold: 512.9,
    fullRunes: { primaryRuneTree: { id: 8000 }, secondaryRuneTree: { id: 8100 }, generalRunes: [{ id: 8008 }], statRunes: [{ id: 5005 }] },
    championStats: { attackDamage: 80.456, healthRegenRate: 1.5, resourceType: 'MANA', armor: '30' },
    abilities: { Q: { abilityLevel: 3 }, W: {} },
  });

  assert.deepStrictEqual(me, {
    name: 'Me#1',
    gold: 512,
    runes: { primaryStyleId: 8000, subStyleId: 8100, selectedPerkIds: [8008, 5005] },
    stats: { attackDamage: 80.46, healthRegenRate: 1.5 },
    abilities: { Q: 3, W: 0, E: 0, R: 0 },
  });
});

test('an empty active player block leaves no gold, runes or stats', () => {
  const me = meOf(player, {});

  assert.deepStrictEqual([me.gold, me.runes, me.stats, me.abilities], [0, null, {}, { Q: 0, W: 0, E: 0, R: 0 }]);
});
