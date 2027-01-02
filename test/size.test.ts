// The app once went from 13 to 130 thousand lines in six days. Something large gets in when something
// leaves, or when the ceiling is raised on purpose.
import fs from 'node:fs';
import path from 'node:path';
import { expect, test } from 'vitest';

const ROOT = path.join(import.meta.dirname, '..');
const FOLDERS = ['src', 'src-tauri/src', 'src-tauri/crates', 'test', 'scripts'];
// What was there when the simulator left, and a tenth more.
const CEILING = 49_000;

const isWritten = (file: string) => /\.(ts|tsx|rs|css)$/.test(file) && !file.endsWith('generatedTypes.ts');

const linesOf = (folder: string) => fs.readdirSync(path.join(ROOT, folder), { recursive: true, withFileTypes: true })
  .filter((entry) => entry.isFile() && isWritten(entry.name))
  .reduce((sum, entry) => sum + fs.readFileSync(path.join(entry.parentPath, entry.name), 'utf8').split('\n').length - 1, 0);

test('the code stays under its ceiling, tests included', () => {
  const lines = FOLDERS.reduce((sum, folder) => sum + linesOf(folder), 0);
  expect(lines).toBeGreaterThan(CEILING / 2);
  expect(lines, 'take something out before putting more in').toBeLessThanOrEqual(CEILING);
});
