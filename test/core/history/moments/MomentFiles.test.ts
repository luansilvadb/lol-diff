// The folder of moments: one file per match, the latest fifty, deleted with the history.
import { test } from 'vitest';
import assert from 'node:assert';
import { MomentFiles, LIMIT } from '../../../../src/core/history/moments/MomentFiles.ts';
import { MomentLog } from '../../../../src/core/history/moments/MomentLog.ts';
import { readMoments } from '../../../../src/core/history/moments/readMoments.ts';
import { nodeStorage, tempDir } from '../../../helpers.ts';
import { db, held, ranked } from './games.ts';

const DIR = 'profiles/a/moments';
const HOUR = 3_600_000;
const START = Date.parse('2026-12-01T00:00:00Z');

// The nth match of a long series, an hour apart.
function match(n: number, historyId: string | null = null) {
  const game = held(600, []);
  const log = new MomentLog(game, { app: null, patch: null }, START + n * HOUR);
  log.poll(db, game, ranked, START + n * HOUR);
  log.data.match.historyId = historyId;
  log.live = false;
  return log;
}

function folder() {
  const storage = nodeStorage(tempDir());
  const files = new MomentFiles(storage);
  files.use('profiles/a');
  const all = async () => (await storage.list(DIR)).sort();
  const used = async () => (await all()).filter((n) => !n.startsWith('free-'));
  return { storage, files, all, used };
}

test('nothing is written before there is a profile', async () => {
  const storage = nodeStorage(tempDir());
  await new MomentFiles(storage).save(match(0));

  assert.deepStrictEqual(await storage.list('moments'), []);
});

test('a file is named by when and what was played, and takes the history entry when there is one', async () => {
  const { files, used } = folder();
  const log = match(0);
  await files.save(log);
  assert.strictEqual((await used())[0], '20261130T235000Z_Ahri.json');

  log.data.match.historyId = '991';
  await files.save(log);
  assert.deepStrictEqual(await used(), ['20261130T235000Z_Ahri_991.json']);
});

test(`the latest ${LIMIT} matches stay, the oldest give their place`, async () => {
  const { files, all, used } = folder();
  for (let n = 0; n < LIMIT + 2; n++) await files.save(match(n));

  const names = await all();
  assert.strictEqual(names.length, LIMIT);
  assert.deepStrictEqual(await used(), names);
  assert.strictEqual(names[0], '20261201T015000Z_Ahri.json');
});

test('deleting a history entry empties its file, which the next match takes', async () => {
  const { storage, files, all, used } = folder();
  await files.save(match(0, '1'));
  await files.save(match(1, '2'));

  await files.remove('1');

  assert.deepStrictEqual(await used(), ['20261201T005000Z_Ahri_2.json']);
  const freed = (await all()).find((n) => n.startsWith('free-'))!;
  assert.strictEqual(await storage.read(`${DIR}/${freed}`), '');
  await files.save(match(2));
  assert.deepStrictEqual((await all()).length, 2);
  assert.strictEqual((await used()).length, 2);
});

test('a deleted match is not written again by what is still in memory', async () => {
  const { files, used } = folder();
  const log = match(0, '1');
  await files.save(log);

  await files.remove('1');
  await files.save(log);

  assert.deepStrictEqual(await used(), []);
});

test('clearing the history empties every file but that of the match being played', async () => {
  const { storage, files, all, used } = folder();
  await files.save(match(0, '1'));
  await files.save(match(1));
  const running = match(2);
  running.live = true;
  await files.save(running);

  await files.clear();

  assert.deepStrictEqual(await used(), ['20261201T015000Z_Ahri.json']);
  for (const name of (await all()).filter((n) => n.startsWith('free-'))) assert.strictEqual(await storage.read(`${DIR}/${name}`), '');
});

test('a reader takes its own format only', () => {
  const file = match(0).data;

  assert.deepStrictEqual(readMoments(JSON.stringify(file)), file);
  assert.strictEqual(readMoments(JSON.stringify({ ...file, version: 2 })), null);
  assert.strictEqual(readMoments(''), null);
  assert.strictEqual(readMoments(null), null);
  assert.strictEqual(readMoments('{"version":1'), null);
});
