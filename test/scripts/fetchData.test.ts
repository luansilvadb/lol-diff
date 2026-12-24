// `npm run fetch-data`: what it asks of the Rust binaries, and that a local build that fails
// leaves the database that was there.
import fs from 'node:fs';
import path from 'node:path';
import { test } from 'vitest';
import assert from 'node:assert';
import { fetchData, parseFetchArgs, type Cargo } from '../../scripts/lib/fetchData.ts';
import { tempDir } from '../helpers.ts';

function folders() {
  const dir = tempDir('fetch-');
  const out = path.join(dir, 'resources', 'data');
  fs.mkdirSync(out, { recursive: true });
  fs.writeFileSync(path.join(out, 'meta.json'), 'old');
  return { out, work: path.join(dir, 'work') };
}

test('the arguments', () => {
  assert.deepStrictEqual(parseFetchArgs([]), { local: false, url: null });
  assert.deepStrictEqual(parseFetchArgs(['--local']), { local: true, url: null });
  assert.deepStrictEqual(parseFetchArgs(['--url', 'http://127.0.0.1:1/']), { local: false, url: 'http://127.0.0.1:1/' });
  for (const args of [['--locale'], ['--url'], ['--local', '--url', 'x']]) assert.throws(() => parseFetchArgs(args));
});

test('by default the published database is downloaded into the folder', () => {
  const calls: unknown[] = [];
  const { out, work } = folders();
  fetchData({ local: false, url: null }, { out, work }, (...call) => calls.push(call));
  assert.deepStrictEqual(calls, [['gamedata-client', ['--out', out]]]);
});

test('a local build is made aside, sealed and then put in place', () => {
  const calls: string[] = [];
  const { out, work } = folders();
  const cargo: Cargo = (crate) => {
    calls.push(crate);
    fs.mkdirSync(work, { recursive: true });
    fs.writeFileSync(path.join(work, crate), '');
  };
  fetchData({ local: true, url: null }, { out, work }, cargo);
  assert.deepStrictEqual(calls, ['gamedata-builder', 'gamedata-client']);
  assert.deepStrictEqual(fs.readdirSync(out).sort(), ['gamedata-builder', 'gamedata-client']);
});

test('a local build that fails leaves what was there', () => {
  const { out, work } = folders();
  assert.throws(() => fetchData({ local: true, url: null }, { out, work }, () => { throw new Error('offline'); }));
  assert.strictEqual(fs.readFileSync(path.join(out, 'meta.json'), 'utf8'), 'old');
});
