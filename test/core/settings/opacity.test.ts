// The floor of the widget's background opacity, as saved values are read.
import { test } from 'vitest';
import assert from 'node:assert';
import { nodeStorage, tempDir } from '../../helpers.ts';
import { DEFAULTS } from '../../../src/core/settings/defaults.ts';
import { OPACITY_MIN, savedOpacity } from '../../../src/core/settings/opacity.ts';
import { Settings } from '../../../src/core/settings/Settings.ts';

const loaded = async (overlay: object) => {
  const storage = nodeStorage(tempDir());
  await storage.write('settings.json', JSON.stringify({ alwaysOnTop: true, overlay }));
  return (await new Settings(storage).load()).get();
};

test('a saved opacity below 70% becomes 70%, at or above it stays', () => {
  assert.strictEqual(OPACITY_MIN, 0.7);
  for (const low of [0.4, 0.55, 0.69, 0, -1]) assert.strictEqual(savedOpacity(low), 0.7, String(low));
  for (const kept of [0.7, 0.71, 0.92, 1]) assert.strictEqual(savedOpacity(kept), kept, String(kept));
});

test('an opacity above 100% or that is not a number is corrected', () => {
  assert.strictEqual(savedOpacity(5), 1);
  for (const invalid of [null, undefined, '0.5', '0.9', NaN, Infinity, {}, []]) {
    assert.strictEqual(savedOpacity(invalid), DEFAULTS.overlay.opacity, String(invalid));
  }
});

test('loading raises a low saved opacity and keeps the other widget settings', async () => {
  const own = { enabled: false, scale: 1.2, bounds: { x: 10, y: 20 }, toggleKey: 'Alt+H' };
  for (const [saved, used] of [[0.4, 0.7], [0.7, 0.7], [0.85, 0.85], ['low', DEFAULTS.overlay.opacity], [null, DEFAULTS.overlay.opacity]]) {
    const settings = await loaded({ ...own, opacity: saved });

    assert.deepStrictEqual(settings.overlay, { ...own, opacity: used }, `saved opacity: ${saved}`);
    assert.strictEqual(settings.alwaysOnTop, true);
  }
});
