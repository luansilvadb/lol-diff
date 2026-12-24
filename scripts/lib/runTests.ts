// Before anything is packaged: the newest published database and passing tests.
import path from 'node:path';
import { bundledDatabase, inspectDatabase } from './bundledDatabase.ts';
import { npm, root } from './run.ts';

export function runTests({ publishing }: { publishing: boolean }) {
  const folder = path.join(root, 'resources', 'data');
  bundledDatabase({
    publishing,
    update: () => npm('run', 'fetch-data'),
    inspect: () => inspectDatabase(folder),
    warn: (message) => console.warn(`\n! ${message}`),
  });
  npm('test');
}
