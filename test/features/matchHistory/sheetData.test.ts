// Which account the player sheet shows, or why it shows none.
import { test } from 'vitest';
import assert from 'node:assert';
import { sheetData, type SheetSources } from '../../../src/features/matchHistory/sheetData.ts';

const nothing: SheetSources = {
  puuid: 'other', self: false, simulated: false, reachable: true, profile: null,
  matches: { games: [], syncing: false }, remote: { value: undefined, error: null },
};
const profile = { puuid: 'me', gameName: 'Name', tagLine: 'BR1' };
const own: SheetSources = { ...nothing, puuid: 'me', self: true, reachable: false, profile };
const remote = { puuid: 'other', name: 'Them', tag: 'T', level: 30, icon: null, ranks: { solo: null, flex: null }, games: [], historyHidden: true, analysis: null! };

test('the account\'s own comes from the profile and History, without the client', () => {
  assert.deepStrictEqual(sheetData(own), {
    self: true, simulated: false, missing: null,
    account: { puuid: 'me', name: 'Name', tag: 'BR1', level: null, ranks: null, games: [], hidden: false },
  });
});

test('the own games are awaited only while there are none yet', () => {
  assert.strictEqual(sheetData({ ...own, matches: { games: [], syncing: true } }).missing, 'player.loading');
  assert.strictEqual(sheetData({ ...own, matches: { games: [{} as never], syncing: true } }).missing, null);
});

test('the reasons for no account, in order', () => {
  const failed = { value: undefined, error: new Error('x') };
  assert.strictEqual(sheetData({ ...nothing, puuid: null, reachable: false, remote: failed }).missing, 'player.noPuuid');
  assert.strictEqual(sheetData({ ...nothing, reachable: false, remote: failed }).missing, 'player.offline');
  assert.strictEqual(sheetData({ ...nothing, remote: { value: remote, error: new Error('x') } }).missing, 'player.failed');
  assert.strictEqual(sheetData(nothing).missing, 'player.loading');
  assert.strictEqual(sheetData({ ...nothing, remote: { value: null, error: null } }).missing, 'player.loading');
});

test('another player\'s account comes from the client', () => {
  const { account, missing } = sheetData({ ...nothing, remote: { value: remote, error: null } });
  assert.strictEqual(missing, null);
  assert.deepStrictEqual(account, { ...remote, hidden: true });
});
