// The player's rune page against the suggested one.
import { test } from 'vitest';
import assert from 'node:assert';
import { comparePage } from '../../../src/features/liveGame/runeCompare.ts';
import type { RunePage } from '../../../src/core/recommendation/generatedTypes.ts';
import type { LiveRunePage } from '../../../src/core/live/types.ts';
import { fixture } from '../../helpers.ts';

const rec = fixture<RunePage>({ selectedPerkIds: [1, 2, 3, 4, 5, 6, 7, 8, 9] });
const page = (selectedPerkIds: number[]) => fixture<LiveRunePage>({ selectedPerkIds });

test('the same runes in another order are no difference', () => {
  const result = comparePage(rec, page([1, 4, 2, 3, 6, 5, 7, 8, 9]));
  assert.strictEqual(result?.differences, 0);
});

test('each different rune is paired with the one the suggestion has instead', () => {
  const result = comparePage(rec, page([10, 2, 11, 4, 5, 12, 7, 13, 9]));
  assert.strictEqual(result?.differences, 4);
  assert.deepStrictEqual(result?.keystone, { id: 10, suggestion: 1 });
  assert.deepStrictEqual(result?.runes.filter((r) => r.suggestion !== null), [{ id: 11, suggestion: 3 }, { id: 12, suggestion: 6 }]);
  assert.deepStrictEqual(result?.shards[1], { id: 13, suggestion: 8 });
});

test('without a page read there is nothing to compare', () => {
  assert.strictEqual(comparePage(rec, null), null);
  assert.strictEqual(comparePage(rec, page([])), null);
});

// Real trees: Domination with Sorcery is suggested.
const [DOMINATION, SORCERY, PRECISION, RESOLVE] = [8100, 8200, 8000, 8400];
const SHARDS = [5008, 5008, 5001];
const suggested = fixture<RunePage>({ primaryStyleId: DOMINATION, subStyleId: SORCERY, selectedPerkIds: [8112, 8143, 8140, 8106, 8226, 8210, ...SHARDS] });

// Compares a page taken in game and checks what holds for every one of them.
function compare(primaryStyleId: number, subStyleId: number | null, runes: number[], shards = SHARDS) {
  const mine = [...runes, ...shards];
  const result = comparePage(suggested, fixture<LiveRunePage>({ primaryStyleId, subStyleId, selectedPerkIds: mine }))!;
  const slots = [result.keystone, ...result.runes];
  assert.deepStrictEqual(slots.filter((s) => s.suggestion !== null && mine.includes(s.suggestion)), [], 'a rune already taken is never suggested');
  assert.deepStrictEqual(slots.filter((s) => s.suggestion !== null && suggested.selectedPerkIds.includes(s.id)), [], 'a suggested rune is never marked to swap');
  return result;
}

const swaps = (result: ReturnType<typeof compare>) => result.runes.filter((r) => r.suggestion !== null).map((r) => [r.id, r.suggestion]);

test('the suggested page itself has no difference', () => {
  const result = compare(DOMINATION, SORCERY, [8112, 8143, 8140, 8106, 8226, 8210]);
  assert.strictEqual(result.differences, 0);
  assert.strictEqual(result.keystone.suggestion, null);
  assert.deepStrictEqual(result.trees, { primary: null, sub: null });
});

test('the two suggested trees the other way round keep the runes that are right', () => {
  const result = compare(SORCERY, DOMINATION, [8214, 8226, 8210, 8237, 8143, 8140]);
  assert.deepStrictEqual(result.trees, { primary: DOMINATION, sub: SORCERY });
  assert.deepStrictEqual(result.keystone, { id: 8214, suggestion: 8112 });
  assert.deepStrictEqual(swaps(result), [[8237, 8106]]);
  assert.strictEqual(result.differences, 2);
});

test('inverted trees pair each wrong rune with one of its own tree while there is one', () => {
  const result = compare(SORCERY, DOMINATION, [8214, 8226, 8210, 8237, 8139, 8135]);
  assert.deepStrictEqual(swaps(result), [[8237, 8106], [8139, 8143], [8135, 8140]]);
});

test('another primary tree is named and its runes are swapped for the suggested ones', () => {
  const result = compare(PRECISION, SORCERY, [8010, 9111, 9104, 8014, 8226, 8210]);
  assert.deepStrictEqual(result.trees, { primary: DOMINATION, sub: null });
  assert.deepStrictEqual(result.keystone, { id: 8010, suggestion: 8112 });
  assert.deepStrictEqual(swaps(result), [[9111, 8143], [9104, 8140], [8014, 8106]]);
});

test('another secondary tree is named and only its two runes are swapped', () => {
  const result = compare(DOMINATION, RESOLVE, [8112, 8143, 8140, 8106, 8444, 8451]);
  assert.deepStrictEqual(result.trees, { primary: null, sub: SORCERY });
  assert.strictEqual(result.keystone.suggestion, null);
  assert.deepStrictEqual(swaps(result), [[8444, 8226], [8451, 8210]]);
});

test('a single different rune is the only difference', () => {
  const result = compare(DOMINATION, SORCERY, [8112, 8139, 8140, 8106, 8226, 8210]);
  assert.deepStrictEqual(swaps(result), [[8139, 8143]]);
  assert.strictEqual(result.differences, 1);
  assert.deepStrictEqual(result.trees, { primary: null, sub: null });
});

test('different shards are reported by row', () => {
  const result = compare(DOMINATION, SORCERY, [8112, 8143, 8140, 8106, 8226, 8210], [5005, 5010, 5001]);
  assert.deepStrictEqual(result.shards, [{ id: 5005, suggestion: 5008 }, { id: 5010, suggestion: 5008 }, { id: 5001, suggestion: null }]);
  assert.strictEqual(result.differences, 2);
  assert.deepStrictEqual(swaps(result), []);
});

test('a secondary tree the game leaves out is not reported as different', () => {
  const result = compare(DOMINATION, null, [8112, 8143, 8140, 8106, 8226, 8210]);
  assert.deepStrictEqual(result.trees, { primary: null, sub: null });
});
