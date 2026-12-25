// The saved matches go to the engine once per list, trimmed to what it reads; the questions name
// them by the version the engine gives.
import { test } from 'vitest';
import assert from 'node:assert';
import { SentHistory } from '../../../src/features/builds/SentHistory.ts';
import { StaleBase } from '../../../src/features/builds/StaleBase.ts';
import type { LearningEntry } from '../../../src/core/history/types.ts';
import { fixture } from '../../helpers.ts';

const entry = (id: string) => fixture<LearningEntry>({
  id, championId: 'Ahri', role: 'MIDDLE', opponentId: 'Zed', enemies: [{ championId: 'Zed', position: 'MIDDLE', items: [3142], kills: 3 }],
  items: [6655], win: true, purchases: [{ id: 6655, t: 1 }], gold: [[1, 2, 3]],
});

function setup() {
  let list: LearningEntry[] = [entry('1')];
  const uploads: LearningEntry[][] = [];
  const sent = new SentHistory({ history: async ({ entries }) => uploads.push(entries) }, { learnFrom: () => list });
  return { sent, uploads, change: (next: LearningEntry[]) => { list = next; } };
}

test('a list is sent once, with only what the engine reads', async () => {
  const { sent, uploads, change } = setup();

  assert.deepStrictEqual(await Promise.all([sent.with(async (v) => v), sent.with(async (v) => v)]), [1, 1]);
  assert.deepStrictEqual(uploads[0], [{
    id: '1', championId: 'Ahri', role: 'MIDDLE', opponentId: 'Zed', items: [6655], win: true,
    enemies: [{ championId: 'Zed', position: 'MIDDLE', items: [3142] }],
  }]);

  change([entry('2')]);
  assert.strictEqual(await sent.with(async (v) => v), 2);
  change([]);
  assert.strictEqual(await sent.with(async (v) => v), 0);
  assert.strictEqual(uploads.length, 2);
});

test('a version the engine no longer keeps is sent again', async () => {
  const { sent, uploads } = setup();
  let refused = false;
  const answer = await sent.with(async (version) => {
    if (!refused) { refused = true; throw new Error('history out of date'); }
    return version;
  });

  assert.deepStrictEqual([answer, uploads.length], [2, 2]);
});

test('a question overtaken by another list is dropped, and other errors pass through', async () => {
  const { sent, change } = setup();

  await assert.rejects(sent.with(async () => { change([entry('2')]); throw new Error('history out of date'); }), StaleBase);
  await assert.rejects(sent.with(async () => { throw new Error('no database: there is none yet'); }), /no database/);
});
