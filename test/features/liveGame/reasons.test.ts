// Why an item is worth buying, in words.
import { test } from 'vitest';
import assert from 'node:assert';
import { reasonTexts } from '../../../src/features/liveGame/reasons.ts';
import { t } from '../../draw.ts';

test('the reasons of the engine are said, and without any, what the item gives', () => {
  const reasons = [{ key: 'why.healers', params: { champs: 'Zed,Darius' } }, { key: 'why.armor.team' }];

  assert.deepStrictEqual(reasonTexts(t, { reasons, stats: ['ap'] }), ['Cuts the healing of Zed and Darius', t('why.armor.team')]);
  assert.deepStrictEqual(reasonTexts(t, { reasons: [], stats: ['ap', 'mr'] }), [`${t('stat.ap')}, ${t('stat.mr')}`]);
  assert.deepStrictEqual(reasonTexts(t, { reasons: [], stats: [] }), []);
});
