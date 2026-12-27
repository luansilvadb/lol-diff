// The database of the installer: when `dist` and `release` accept what is in resources/data.
import { createHash } from 'node:crypto';
import fs from 'node:fs';
import path from 'node:path';
import { test } from 'vitest';
import assert from 'node:assert';
import { bundledDatabase, inspectDatabase, type Inspection } from '../../scripts/lib/bundledDatabase.ts';
import { SCHEMA } from '../../src/core/data/generatedTypes.ts';
import { tempDir } from '../helpers.ts';

function outcome(found: Inspection, { publishing = false, offline = false } = {}) {
  const warnings: string[] = [];
  const calls: string[] = [];
  let error = '';
  try {
    bundledDatabase({
      publishing,
      update: () => { calls.push('update'); if (offline) throw new Error('no network'); },
      inspect: () => { calls.push('inspect'); return found; },
      warn: (message) => warnings.push(message),
    });
  } catch (e) { error = (e as Error).message; }
  return { calls, warnings, error };
}

const published = { release: 3, patch: '16.3.1' };
const local = { release: 0, patch: '16.3.1' };

test('the published database is downloaded before it is looked at', () => {
  for (const publishing of [false, true]) {
    assert.deepStrictEqual(outcome(published, { publishing }), { calls: ['update', 'inspect'], warnings: [], error: '' });
  }
});

test('without network a published and usable one ships, with a warning', () => {
  for (const publishing of [false, true]) {
    const result = outcome(published, { publishing, offline: true });
    assert.strictEqual(result.error, '');
    assert.match(result.warnings[0], /release 3.*no network/);
  }
});

test('one built here goes into a test installer with a warning, never into a release', () => {
  const dist = outcome(local, { offline: true });
  assert.strictEqual(dist.error, '');
  assert.match(dist.warnings[0], /release 0.*test only/);
  const release = outcome(local, { publishing: true, offline: true });
  assert.match(release.error, /release needs a published database/);
});

test('an unusable database stops both, updated or not', () => {
  for (const [publishing, offline] of [[false, false], [true, true], [false, true]]) {
    assert.match(outcome({ problem: 'champions.json is missing or changed' }, { publishing, offline }).error, /not usable \(champions/);
  }
});

const META = JSON.stringify({ schema: SCHEMA, version: '16.3.1', languages: ['pt-BR', 'en'] });

function folder(change: { format?: number; meta?: string; lacking?: string } = {}) {
  const dir = tempDir('bundled-');
  const files = { 'meta.json': change.meta ?? META, 'champions.json': '[]', 'strength.json': '{}', 'tested.json': '{}' };
  const entries = Object.entries(files).filter(([name]) => name !== change.lacking).map(([name, content]) => {
    fs.writeFileSync(path.join(dir, name), content);
    return { path: name, size: content.length, sha256: createHash('sha256').update(content).digest('hex') };
  });
  const manifest = { format: change.format ?? SCHEMA, release: 2, patch: '16.3.1', publishedAt: '', files: entries };
  fs.writeFileSync(path.join(dir, 'manifest.json'), JSON.stringify(manifest));
  return dir;
}

test('a folder is usable when its files are what its manifest says, in every language', () => {
  assert.deepStrictEqual(inspectDatabase(folder()), { release: 2, patch: '16.3.1' });

  const changed = folder();
  fs.writeFileSync(path.join(changed, 'champions.json'), '{}');
  assert.deepStrictEqual(inspectDatabase(changed), { problem: 'champions.json is missing or changed' });

  assert.ok('problem' in inspectDatabase(folder({ format: SCHEMA - 1 })));
  for (const lacking of ['strength.json', 'tested.json']) {
    assert.deepStrictEqual(inspectDatabase(folder({ lacking })), { problem: `incomplete: no ${lacking}` });
  }
  assert.deepStrictEqual(inspectDatabase(folder({ meta: JSON.stringify({ languages: ['en'] }) })), { problem: 'languages missing: pt-BR' });
  assert.ok('problem' in inspectDatabase(tempDir('bundled-empty-')));
});
