// What the widget says about the next purchase (needs `npm run fetch-data`).
import { test } from 'vitest';
import assert from 'node:assert';
import type { PlayingGame } from '../../../src/core/live/types.ts';
import type { MatchAnswer } from '../../../src/core/recommendation/generatedTypes.ts';
import { GameData } from '../../../src/features/database/GameData.ts';
import { goldFraction, purchaseView, readyToBuy, stripView } from '../../../src/features/widget/purchaseView.ts';
import { fixture, loadDatabase } from '../../helpers.ts';

const db = loadDatabase();
const data = new GameData(db, { champions: {}, items: {}, runes: {}, summoners: {} }, (rel) => rel);
const id = (name: string) => db.items.find((i) => i.nameEn === name)!.id;
const ids = { ring: id("Doran's Ring"), potion: id('Health Potion'), luden: id("Luden's Echo"), zhonya: id("Zhonya's Hourglass"), rod: id('Needlessly Large Rod') };

const game = (gold: number, items: number[] = [ids.luden]) => fixture<PlayingGame>({ me: { gold, items } });
const startersGold = db.itemById[ids.ring].gold.total + 2 * db.itemById[ids.potion].gold.total;
// `starting`: nothing bought yet, as the engine answers it.
const model = (next: unknown = { id: ids.zhonya, cost: 2850, buy: { id: ids.rod, cost: 1200 } }, starting = false) => fixture<MatchAnswer>({
  owned: [ids.luden], fullIds: [ids.luden, ids.zhonya], starting, startersCost: startersGold,
  build: { starters: [{ id: ids.ring, count: 1 }, { id: ids.potion, count: 2 }], next },
});
const starting = () => model(undefined, true);

test('before the first item it is the starting set, priced whole', () => {
  const view = purchaseView(data, game(startersGold - 50, []), starting());
  assert.deepStrictEqual([view.state, view.cost, view.missing, view.part], ['starters', startersGold, 50, null]);
  assert.strictEqual(view.items.length, 2);
  assert.strictEqual(readyToBuy(view), false);
  assert.strictEqual(readyToBuy(purchaseView(data, game(startersGold, []), starting())), true);
});

test('the next item with the gold missing and the part already affordable', () => {
  const view = purchaseView(data, game(2411), model());
  assert.deepStrictEqual([view.state, view.cost, view.missing], ['item', 2850, 439]);
  assert.deepStrictEqual(view.items, [{ id: ids.zhonya, count: 1 }]);
  assert.deepStrictEqual(view.part, { id: ids.rod, cost: 1200 });
  assert.strictEqual(readyToBuy(view), true);
  assert.strictEqual(goldFraction(view), 2411 / 2850);
});

test('with the gold for the whole item no part is named', () => {
  const view = purchaseView(data, game(3000), model());
  assert.deepStrictEqual([view.missing, view.part, readyToBuy(view), goldFraction(view)], [0, null, true, 1]);
});

test('with nothing affordable there is nothing ready', () => {
  const view = purchaseView(data, game(100), model({ id: ids.zhonya, cost: 2850, buy: null }));
  assert.deepStrictEqual([view.missing, view.part, readyToBuy(view)], [2750, null, false]);
});

test('a part that is the item itself, as a stale plan gives, is not a part', () => {
  const view = purchaseView(data, game(2849), model({ id: ids.zhonya, cost: 2850, buy: { id: ids.zhonya, cost: 2850 } }));
  assert.strictEqual(view.part, null);
});

test('nothing left in the order, or an item the database lacks, is a finished build', () => {
  for (const next of [null, { id: 999999, cost: 100, buy: null }]) {
    const view = purchaseView(data, game(5000), model(next));
    assert.deepStrictEqual([view.state, view.items, readyToBuy(view)], ['done', [], false]);
  }
});

test('the buy order marks what is bought and the item being saved for', () => {
  const m = model();
  assert.deepStrictEqual(stripView(m, purchaseView(data, game(100), m)), [
    { id: ids.luden, owned: true, next: false },
    { id: ids.zhonya, owned: false, next: true },
  ]);
  assert.ok(stripView(m, purchaseView(data, game(500, []), starting())).every((s) => !s.next));
});
