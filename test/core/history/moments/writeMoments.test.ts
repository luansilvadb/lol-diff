// The text of a file of moments: what is left out of it comes back when it is read, and how large
// it gets at its worst.
import { test } from 'vitest';
import assert from 'node:assert';
import { advisedOf } from '../../../../src/core/history/moments/advised.ts';
import { MomentLog } from '../../../../src/core/history/moments/MomentLog.ts';
import { readMoments } from '../../../../src/core/history/moments/readMoments.ts';
import type { MomentContext } from '../../../../src/core/history/moments/types.ts';
import { writeMoments } from '../../../../src/core/history/moments/writeMoments.ts';
import { answer, db, gameAt, item, questionOf, ranked } from './games.ts';

const MINUTES = 40;
const ORDER = ["Luden's Echo", "Sorcerer's Shoes", "Rabadon's Deathcap", "Zhonya's Hourglass", 'Void Staff', 'Shadowflame'].map(item);
const context: MomentContext = { release: 1, revision: 1 };

// Both screens answering about every poll, never twice the same: the most a match can write.
function restless(minutes: number) {
  const log = new MomentLog(gameAt(0), { app: '1.0.0', patch: '16.24.1' });
  const orders = [ORDER, [...ORDER].reverse()];
  for (let t = 0; t < minutes * 60; t += 3) {
    const game = gameAt(t);
    const moment = log.poll(db, game, ranked);
    // One question for both: they wait for the same items.
    const asked = questionOf(game, ORDER);
    for (const order of orders) log.advise(game, moment, advisedOf(answer(order, order[0], 100, asked), 500), context);
  }
  return log.data;
}

test('what is left out of the text comes back when it is read', () => {
  const data = restless(2);
  const text = writeMoments(data);

  assert.ok(text.length < JSON.stringify(data).length);
  assert.ok(JSON.parse(text).moments.some((m: { me?: unknown }) => !m.me));
  const written = JSON.parse(text).moments.map((m: { advice?: { question?: unknown; changed?: object } }) => m.advice);
  // The first question whole, and of the others what changed: nothing, for the second screen.
  assert.deepStrictEqual([!!written[0].question, written.slice(1).some((a: { question?: unknown }) => a.question)], [true, false]);
  assert.deepStrictEqual(written[1].changed, {});
  assert.deepStrictEqual(readMoments(text), JSON.parse(JSON.stringify(data)));
});

test('the file of a match whose recommendation changes at every answer stays within a few MB', () => {
  const data = restless(MINUTES);
  const [written, whole] = [writeMoments(data), JSON.stringify(data)].map((text) => text.length / 1024 / 1024);
  console.log(`worst case, ${MINUTES} min: ${data.moments.length} moments, ${written.toFixed(2)} MiB (${whole.toFixed(2)} MiB with every state written)`);

  assert.strictEqual(data.moments.length, (MINUTES * 60 / 3) * 2);
  assert.ok(written < 4 && written < whole * 0.7, `${written} MiB`);
});
