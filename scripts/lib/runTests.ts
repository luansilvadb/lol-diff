// Before anything is packaged: a usable bundled database and passing tests. A stale snapshot
// must not ship, because the app ignores a database with an older layout.
import fs from 'node:fs';
import path from 'node:path';
import { DATA_LOCALES } from '../../src/core/data/locales.ts';
import { SCHEMA } from '../../src/core/data/store.ts';
import type { DbMeta } from '../../src/core/data/types.ts';
import { fail, npm, root } from './run.ts';

const metaFile = path.join(root, 'resources', 'data', 'meta.json');

function databaseProblem(): string | null {
  let meta: DbMeta | null;
  try {
    meta = JSON.parse(fs.readFileSync(metaFile, 'utf8'));
  } catch (e) {
    return `meta.json is missing or unreadable: ${(e as Error).message}`;
  }
  if (meta?.schema !== SCHEMA) return `schema is ${meta?.schema}, expected ${SCHEMA}`;
  const missing = Object.keys(DATA_LOCALES).filter((lang) => !meta.languages?.includes(lang));
  return missing.length ? `languages missing: ${missing.join(', ')}` : null;
}

export function runTests() {
  const problem = databaseProblem();
  if (problem) {
    console.log(`The bundled database has to be downloaded (${problem}).`);
    npm('run', 'fetch-data');
    const remaining = databaseProblem();
    if (remaining) fail(`resources/data is still not usable: ${remaining}`);
  }
  npm('test');
}
