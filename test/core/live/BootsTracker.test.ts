// Boots the Live Client API does not report (the 2026 role-quest slot, Magical Footwear boots).
import { test } from 'vitest';
import assert from 'node:assert';
import { loadDatabase } from '../../helpers.ts';
import { BootsTracker } from '../../../src/core/live/BootsTracker.ts';
import type { LiveGame } from '../../../src/core/live/types.ts';

const db = loadDatabase();
const id = (n: string) => db.items.find((i) => i.nameEn === n)!.id;
// Which boots are finished ones is the engine's answer, sent with the database.
const finished = new Set([id("Berserker's Greaves"), id("Sorcerer's Shoes")]);
const game = (t: number, items: number[], gold = 0, perks: number[] = [], scores = {}) => ({
  gameTime: t, allies: [], enemies: [],
  me: { items, gold, scores: { kills: 0, deaths: 0, assists: 0, creepScore: 0, wardScore: 0, ...scores }, runes: perks.length ? { primaryStyleId: 8000, subStyleId: 8300, selectedPerkIds: perks } : null },
}) as unknown as LiveGame;

test('boots once seen stay owned after the game stops listing them', () => {
  const tracker = new BootsTracker();
  const greaves = id("Berserker's Greaves");
  tracker.track(game(600, [greaves, id('Infinity Edge')]), db, finished);
  const later = tracker.track(game(1500, [id('Infinity Edge')]), db, finished);
  assert.deepStrictEqual(later.me!.hiddenBoots, { id: greaves, finished: true });
});

test('Magical Footwear boots count once granted, earlier with takedowns', () => {
  const tracker = new BootsTracker();
  assert.strictEqual(tracker.track(game(600, [], 0, [8304]), db, finished).me!.hiddenBoots, undefined);
  // 4 takedowns: granted at 12:00 - 3:00 = 9:00.
  assert.deepStrictEqual(tracker.track(game(545, [], 0, [8304], { kills: 2, assists: 2 }), db, finished).me!.hiddenBoots, { id: 2422, finished: false });
});

test('a big purchase that changed no visible item upgraded the hidden boots', () => {
  const tracker = new BootsTracker();
  const items = [id('Infinity Edge')];
  tracker.track(game(800, items, 1500, [8304]), db, finished);
  assert.deepStrictEqual(tracker.track(game(803, items, 600, [8304]), db, finished).me!.hiddenBoots, { id: null, finished: true });
});

test('boots bought after the bot lane quest, straight into the hidden slot, then upgraded', () => {
  const tracker = new BootsTracker();
  const kraken = id('Kraken Slayer');
  const dagger = id('Dagger');
  tracker.track(game(900, [kraken, dagger], 700), db, finished);
  // Boots (300) bought: nothing visible changed.
  assert.deepStrictEqual(tracker.track(game(903, [kraken, dagger], 400), db, finished).me!.hiddenBoots, { id: 1001, finished: false });
  // Berserker's Greaves from them: the Dagger is used up, 300 + another Dagger paid.
  const later = tracker.track(game(1200, [kraken], 1000), db, finished);
  assert.strictEqual(later.me!.hiddenBoots!.finished, false);
  assert.deepStrictEqual(tracker.track(game(1203, [kraken], 400), db, finished).me!.hiddenBoots, { id: null, finished: true });
});

test('an elixir or a sale is not taken for hidden boots', () => {
  const tracker = new BootsTracker();
  const items = [id('Kraken Slayer'), id('Infinity Edge')];
  tracker.track(game(1500, items, 900), db, finished);
  assert.strictEqual(tracker.track(game(1503, items, 400), db, finished).me!.hiddenBoots, undefined);
  const doran = id("Doran's Blade");
  tracker.track(game(1600, [...items, doran], 900), db, finished);
  assert.strictEqual(tracker.track(game(1603, items, 900 + db.itemById[doran].gold.sell), db, finished).me!.hiddenBoots, undefined);
});

test('opened in the middle of the match, it knows the boots by how fast the player walks', () => {
  const at = (speed: number, items: number[] = [], perks: number[] = []) => {
    const now = game(1500, items, 0, perks);
    return { ...now, me: { ...now.me!, championId: 'Seraphine', stats: { moveSpeed: speed } } };
  };
  const seen = (...polls: LiveGame[]) => {
    const tracker = new BootsTracker();
    return polls.map((poll) => tracker.track(poll, db, finished).me!.hiddenBoots).at(-1);
  };
  // She walks at 330 without any; several pairs give 45, and plain Boots 25.
  assert.deepStrictEqual(seen(at(375), at(375)), { id: null, finished: true });
  assert.deepStrictEqual(seen(at(355), at(355)), { id: 1001, finished: false });
  assert.deepStrictEqual(seen(at(412.5, [id('Phantom Dancer')]), at(412.5, [id('Phantom Dancer')])), { id: null, finished: true });
  assert.strictEqual(seen(at(330), at(330)), undefined);
  assert.strictEqual(seen(at(393.75), at(393.75)), undefined, 'a bonus on top');
  assert.strictEqual(seen(at(390), at(375)), undefined, 'a bonus wearing off');
  assert.deepStrictEqual(seen(at(375), at(375), at(480)), { id: null, finished: true }, 'known from then on');
});
