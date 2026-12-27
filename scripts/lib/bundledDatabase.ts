// The database that ships with the installer (resources/data): whether the app could use it, and
// what `dist` and `release` accept.
import { createHash } from 'node:crypto';
import fs from 'node:fs';
import path from 'node:path';
import { SCHEMA } from '../../src/core/data/generatedTypes.ts';
import { DATA_LOCALES } from '../../src/core/data/locales.ts';
import { fail } from './run.ts';

export type Inspection = { problem: string } | { release: number; patch: string };

// The app takes no database without them (COUNTED_FILES in src-tauri/crates/gamedata).
const COUNTED_FILES = ['strength.json', 'tested.json'];

interface FileEntry { path: string; sha256: string; size: number }

const readJson = (dir: string, file: string) => JSON.parse(fs.readFileSync(path.join(dir, file), 'utf8'));

function damagedFile(dir: string, files: FileEntry[]): string | undefined {
  return files.find(({ path: rel, sha256, size }) => {
    const file = path.join(dir, rel);
    if (!fs.existsSync(file) || fs.statSync(file).size !== size) return true;
    return createHash('sha256').update(fs.readFileSync(file)).digest('hex') !== sha256;
  })?.path;
}

// What is wrong with the folder, or the release it holds.
export function inspectDatabase(dir: string): Inspection {
  try {
    const manifest = readJson(dir, 'manifest.json');
    if (manifest.format !== SCHEMA) return { problem: `format is ${manifest.format}, expected ${SCHEMA}` };
    if (!Number.isInteger(manifest.release) || !manifest.files?.length) return { problem: 'manifest.json names no release or no files' };
    const lacking = COUNTED_FILES.filter((name) => !manifest.files.some((file: FileEntry) => file.path === name));
    if (lacking.length) return { problem: `incomplete: no ${lacking.join(', ')}` };
    const damaged = damagedFile(dir, manifest.files);
    if (damaged) return { problem: `${damaged} is missing or changed` };
    const meta = readJson(dir, 'meta.json');
    const missing = Object.keys(DATA_LOCALES).filter((lang) => !meta.languages?.includes(lang));
    if (missing.length) return { problem: `languages missing: ${missing.join(', ')}` };
    return { release: manifest.release, patch: manifest.patch };
  } catch (e) {
    return { problem: `not a database folder: ${(e as Error).message}` };
  }
}

export interface Rules {
  // True for a release, false for a test installer.
  publishing: boolean;
  // Downloads the published database over the folder; throws when it cannot.
  update: () => void;
  inspect: () => Inspection;
  warn: (message: string) => void;
}

// The installer takes the newest published database, so it is downloaded before packaging.
// Without it only one that was published may ship; a locally built one (release 0) is for tests.
export function bundledDatabase({ publishing, update, inspect, warn }: Rules): void {
  let failure: string | null = null;
  try { update(); } catch (e) { failure = (e as Error).message; }
  const found = inspect();
  const why = failure ? ` It could not be updated: ${failure}.` : '';
  if ('problem' in found) return fail(`resources/data is not usable (${found.problem}).${why}`);
  if (found.release === 0) {
    if (publishing) return fail(`resources/data was built here (release 0) and a release needs a published database.${why}`);
    warn(`Packaging a database built here (release 0, patch ${found.patch}): for a test only.${why}`);
  } else if (failure) {
    warn(`Packaging release ${found.release}, patch ${found.patch}, already in resources/data.${why}`);
  }
}
