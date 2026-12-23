// Which of the items a player holds are part of their build.
import { test } from 'vitest';
import assert from 'node:assert';
import { GameData } from '../../../src/features/database/GameData.ts';
import type { Db, DbTexts } from '../../../src/core/data/types.ts';
import { fixture } from '../../helpers.ts';

const item = (id: number, category: string) => ({ id, nameEn: `Item ${id}`, category });

const data = new GameData(
  fixture<Db>({
    meta: null,
    champions: [],
    items: [item(1, 'legendary'), item(2, 'consumable'), item(3, 'trinket'), item(4, 'boots')],
    runes: { trees: [], shards: [] },
    summoners: [],
  }),
  fixture<DbTexts>({ champions: {}, items: {}, runes: {}, summoners: {} }),
  (rel) => rel,
);

test('bought drops consumables, trinkets and unknown ids, keeping order and repeats', () => {
  assert.deepStrictEqual(data.bought([4, 2, 1, 999, 3, 1]), [4, 1, 1]);
});
