// The request that shows a champion's art, and who is shown behind the window.
import { test } from 'vitest';
import assert from 'node:assert';
import { firstThatLoads } from '../../../../src/shared/ui/backdrop/champArt.ts';
import { BackdropController } from '../../../../src/shared/ui/backdrop/BackdropController.ts';

test('the next address is tried when one fails; none loading gives no art', async () => {
  assert.strictEqual(await firstThatLoads(['a', 'b'], async (url) => url === 'b'), 'b');
  assert.strictEqual(await firstThatLoads(['a', 'b'], async () => false), null);
});

test('a screen withdraws its own art, not the one that replaced it', () => {
  const backdrop = new BackdropController();
  const first = backdrop.show({ championId: 'Ahri', intensity: 'stage' });
  const second = backdrop.show({ championId: 'Zed', intensity: 'head' });
  first();
  assert.strictEqual(backdrop.store.get().art?.championId, 'Zed');
  second();
  assert.strictEqual(backdrop.store.get().art, null);
});
