// Where a champion's art comes from, and the request that shows it.
import { test } from 'vitest';
import assert from 'node:assert';
import { champArtUrls, firstThatLoads } from '../../../../src/shared/ui/backdrop/champArt.ts';
import { BackdropController } from '../../../../src/shared/ui/backdrop/BackdropController.ts';

const BASE = 'https://ddragon.leagueoflegends.com/cdn/img/champion';

test('the centred art comes first, the splash after it', () => {
  assert.deepStrictEqual(champArtUrls('Ahri'), [`${BASE}/centered/Ahri_0.jpg`, `${BASE}/splash/Ahri_0.jpg`]);
});

test('Fiddlesticks has another name for the centred art only', () => {
  assert.deepStrictEqual(champArtUrls('Fiddlesticks'), [`${BASE}/centered/FiddleSticks_0.jpg`, `${BASE}/splash/Fiddlesticks_0.jpg`]);
});

test('the next address is tried when one fails; none loading gives no art', async () => {
  assert.strictEqual(await firstThatLoads(['a', 'b'], async (url) => url === 'b'), 'b');
  assert.strictEqual(await firstThatLoads(['a', 'b'], async () => false), null);
});

test('a screen withdraws its own art, not the one that replaced it', () => {
  const backdrop = new BackdropController();
  const first = backdrop.show({ championId: 'Ahri', intensity: 'stage' });
  const second = backdrop.show({ championId: 'Zed', intensity: 'atmosphere' });
  first();
  assert.strictEqual(backdrop.store.get().art?.championId, 'Zed');
  second();
  assert.strictEqual(backdrop.store.get().art, null);
});
