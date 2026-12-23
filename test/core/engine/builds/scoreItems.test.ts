// The value of each legendary item on its own for one request (needs `npm run fetch-data`).
import { test } from 'vitest';
import assert from 'node:assert';
import { loadDatabase } from '../../../helpers.ts';
import { scoreItems } from '../../../../src/core/engine/builds/scoreItems.ts';
import type { Threats } from '../../../../src/core/engine/types.ts';

const db = loadDatabase();
const healers: Threats = { ad: 0.5, ap: 0.5, healing: 0.6, tanks: 0, burstAD: 0, burstAP: 0, cc: 0, autoAttack: 0, shields: 0, empty: false };

test('every legendary item is scored, with its situational value kept apart', () => {
  const scored = scoreItems(db, db.byId.Jinx, 'marksman', healers, { championId: 'Jinx' });
  assert.deepStrictEqual(scored.map((s) => s.item), db.items.filter((i) => i.category === 'legendary'));
  for (const s of scored) {
    assert.strictEqual(s.sitScore, s.sit.reduce((sum, r) => sum + r.v, 0), s.item.nameEn);
    assert.deepStrictEqual(s.learned, []);
  }
  const calm = scoreItems(db, db.byId.Jinx, 'marksman', { ...healers, healing: 0 }, { championId: 'Jinx' });
  assert.deepStrictEqual(scored.map((s) => s.base), calm.map((s) => s.base));
  assert.ok(scored.some((s) => s.sit.some((r) => r.key === 'build.grievous')));
});
