// Every rune, item, spell and champion the simulated match names must exist in the database, or
// a patch that drops one leaves a blank in the app (needs `npm run fetch-data`).
import { test } from 'vitest';
import assert from 'node:assert';
import { loadDatabase } from '../../helpers.ts';
import * as demo from '../../../src/core/demo/index.ts';
import { OTHERS } from '../../../src/core/demo/players.ts';
import { BUILDS, PLAYERS, SPELLS } from '../../../src/core/demo/scenario.ts';
import type { RawJson } from '../../../src/core/shared/json.ts';

const db = loadDatabase();
// The whole match, often enough to see every component a player holds on the way.
const moments = Array.from({ length: Math.floor(demo.END / 30) + 1 }, (_, i) => i * 30);
const snapshots: RawJson[] = moments.map((t) => demo.snapshot(db, t));
const profiles = PLAYERS.map((p) => demo.player(db, `demo-${p.name}`)!);
const missing = <T>(ids: T[], known: T[]) => [...new Set(ids)].filter((id) => !known.includes(id));

test('the simulated champions exist', () => {
  assert.deepStrictEqual(missing([...PLAYERS.map((p) => p.champ), ...OTHERS], db.champions.map((c) => c.id)), []);
});

test('the simulated items exist, by the names of the builds and by every id held', () => {
  // An unknown name is silently left out of the inventory, so the names are checked too.
  assert.deepStrictEqual(missing(Object.values(BUILDS).flat(), db.items.map((i) => i.nameEn)), []);
  const held = snapshots.flatMap((s) => s.allPlayers.flatMap((p: RawJson) => p.items.map((i: RawJson) => i.itemID as number)));
  assert.deepStrictEqual(missing<number>(held, db.items.map((i) => i.id)), []);
});

test('the simulated summoner spells exist', () => {
  assert.deepStrictEqual(missing(Object.values(SPELLS).flat(), db.summoners.map((s) => s.key)), []);
  const played = profiles.flatMap((p) => p.games.flatMap((g) => g.players.flatMap((x) => x.spells)));
  assert.deepStrictEqual(missing(played, db.summoners.map((s) => s.id)), []);
});

test('the simulated runes exist and make a page the game would allow', () => {
  const trees = db.runes.trees;
  assert.deepStrictEqual(missing(PLAYERS.map((p) => p.keystone), trees.flatMap((t) => t.slots[0].map((r) => r.id))), []);
  const full = snapshots[0].activePlayer.fullRunes;
  const tree = (id: number) => trees.find((t) => t.id === id);
  const primary = tree(full.primaryRuneTree.id);
  const secondary = tree(full.secondaryRuneTree.id);
  assert.ok(primary && secondary && primary !== secondary);
  const ids: number[] = full.generalRunes.map((r: RawJson) => r.id);
  assert.strictEqual(ids.length, 6);
  const row = (of: typeof primary, id: number) => of!.slots.findIndex((slot) => slot.some((r) => r.id === id));
  assert.deepStrictEqual(ids.slice(0, 4).map((id) => row(primary, id)), [0, 1, 2, 3]);
  const rows = ids.slice(4).map((id) => row(secondary, id));
  assert.ok(rows.every((r) => r > 0) && rows[0] !== rows[1], `secondary runes in rows ${rows}`);
  assert.deepStrictEqual(missing<number>(full.statRunes.map((r: RawJson) => r.id), db.runes.shards.map((s) => s.id)), []);
});
