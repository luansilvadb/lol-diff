// The Velopack package of the current source: the program built without a Tauri installer,
// staged with the database in a clean folder, then `vpk pack` into release/.
import fs from 'node:fs';
import path from 'node:path';
import { npm, root } from './run.ts';
import { vpk } from './vpk.ts';

export const PACK_ID = 'LoLDiff';
export const RELEASE_DIR = 'release';
const WORK_DIR = 'src-tauri/target/velopack';
export const NOTES_FILE = `${WORK_DIR}/notes.md`;
const STAGE_DIR = `${WORK_DIR}/stage`;
const EXE = 'LoL Diff.exe';

export const TAURI_BUILD = ['run', 'tauri', '--', 'build', '--no-bundle'];

export const readPackage = (): { version: string; repository: { url: string } } =>
  JSON.parse(fs.readFileSync(path.join(root, 'package.json'), 'utf8'));

export function packArgs(version: string, withNotes: boolean): string[] {
  return [
    'pack', '--packId', PACK_ID, '--packVersion', version, '--packDir', STAGE_DIR, '--mainExe', EXE,
    '--packTitle', 'LoL Diff', '--packAuthors', 'Rafał Polak', '--icon', 'src-tauri/icons/icon.ico',
    // Without --runtime vpk assumes x86.
    '--runtime', 'win-x64', '--framework', 'webview2', '--noPortable', '--outputDir', RELEASE_DIR,
    ...(withNotes ? ['--releaseNotes', NOTES_FILE] : []),
  ];
}

// Leftovers of earlier builds must not reach a release.
export function emptyReleaseDir() {
  const dir = path.join(root, RELEASE_DIR);
  fs.rmSync(dir, { recursive: true, force: true });
  fs.mkdirSync(dir);
}

export function pack(version: string, withNotes = false) {
  npm(...TAURI_BUILD);
  const stage = path.join(root, STAGE_DIR);
  fs.rmSync(stage, { recursive: true, force: true });
  fs.mkdirSync(stage, { recursive: true });
  fs.copyFileSync(path.join(root, 'src-tauri', 'target', 'release', EXE), path.join(stage, EXE));
  // The app reads the bundled database from `database` next to the program.
  fs.cpSync(path.join(root, 'resources', 'data'), path.join(stage, 'database'), { recursive: true });
  vpk(packArgs(version, withNotes));
}
