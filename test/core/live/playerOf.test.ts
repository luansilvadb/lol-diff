// One player of the in-game list, merged with the client's roster.
import { test } from 'vitest';
import assert from 'node:assert';
import { fixture } from '../../helpers.ts';
import { playerOf } from '../../../src/core/live/playerOf.ts';
import type { Db } from '../../../src/core/data/types.ts';
import type { RosterEntry } from '../../../src/core/lcu/types.ts';

const db = fixture<Db>({
  byId: { Jinx: { id: 'Jinx' } },
  champions: [{ id: 'MonkeyKing' }],
  summoners: [{ id: 11, key: 'SummonerSmite', nameEn: 'Smite' }, { id: 4, key: 'SummonerFlash', nameEn: 'Flash' }],
  itemById: { 1001: { gold: { total: 300 } } },
});
const roster = fixture<RosterEntry[]>([{ championId: 'Jinx', team: 'ORDER', position: 'BOTTOM', puuid: 'a', rank: null }]);
const jinx = { rawChampionName: 'game_character_displayname_Jinx', riotId: 'Jinx#1', team: 'ORDER', position: '' };

test('the roster entry of the same champion and team fills in puuid and position', () => {
  assert.deepStrictEqual([playerOf(jinx, db, roster).puuid, playerOf(jinx, db, roster).position], ['a', 'BOTTOM']);

  const enemy = playerOf({ ...jinx, team: 'CHAOS' }, db, roster);

  assert.deepStrictEqual([enemy.puuid, enemy.position], [null, null]);
});

test('the position the game reports wins over the roster', () => {
  assert.strictEqual(playerOf({ ...jinx, position: 'UTILITY' }, db, roster).position, 'SUPPORT');
});

test('spells resolve by key or English name and are empty when not reported', () => {
  const summonerSpells = { summonerSpellOne: { rawDisplayName: 'GeneratedTip_SummonerSpell_SummonerFlash_DisplayName' }, summonerSpellTwo: { displayName: 'Smite' } };

  assert.deepStrictEqual(playerOf({ ...jinx, summonerSpells }, db, null).spells, [4, 11]);
  assert.deepStrictEqual(playerOf(jinx, db, null).spells, []);
});

test('items add up their gold and a dead player has a whole respawn time', () => {
  const player = playerOf({ ...jinx, items: [{ itemID: 1001 }, { itemID: 9999 }], isDead: true, respawnTimer: 12.2 }, db, null);

  assert.deepStrictEqual([player.items, player.itemGold, player.dead, player.respawn], [[1001, 9999], 300, true, 13]);
});

test('a champion the game names only by its display name is found', () => {
  assert.strictEqual(playerOf({ championName: 'Monkey King' }, db, null).championId, 'MonkeyKing');
});
