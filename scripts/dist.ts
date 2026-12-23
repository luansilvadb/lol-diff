// `npm run dist`: builds the Windows installer natively (needs Rust + MSVC) into release/.
// Runs on Node with type stripping, like fetch-data. Extra arguments go to `tauri build`.
import { spawnSync } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import { DATA_LOCALES } from '../src/core/data/locales.ts';
import { SCHEMA } from '../src/core/data/store.ts';
import type { DbMeta } from '../src/core/data/types.ts';

const root = path.join(import.meta.dirname, '..');
const metaFile = path.join(root, 'resources', 'data', 'meta.json');

function fail(message: string): never {
  console.error(`\n✖ ${message}`);
  process.exit(1);
}

// Tools are started from their JS entry points with Node itself: on Windows npm/npx are .cmd
// files that need a shell, and a shell would mangle arguments such as the JSON of `--config`.
function run(step: string, args: string[]) {
  console.log(`\n> ${step}`);
  const { status, signal, error } = spawnSync(process.execPath, args, { cwd: root, stdio: 'inherit' });
  if (error) fail(`${step} could not start: ${error.message}`);
  if (status !== 0) fail(`${step} failed (${signal ?? `exit code ${status}`})`);
}

// A stale snapshot must not be packaged: the app ignores a database with an older layout.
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

const problem = databaseProblem();
if (problem) {
  console.log(`The bundled database has to be downloaded (${problem}).`);
  run('fetch-data', ['--experimental-strip-types', path.join('scripts', 'fetch-data.ts')]);
  const remaining = databaseProblem();
  if (remaining) fail(`resources/data is still not usable: ${remaining}`);
}

run('tests', [path.join('node_modules', 'vitest', 'vitest.mjs'), 'run']);

const startedAt = Date.now();
const tauri = path.join('node_modules', '@tauri-apps', 'cli', 'tauri.js');
run('tauri build', [tauri, 'build', '--bundles', 'nsis', ...process.argv.slice(2)]);

const { version } = JSON.parse(fs.readFileSync(path.join(root, 'package.json'), 'utf8'));
const target = path.join(root, 'src-tauri', 'target', 'release');
const setup = path.join(target, 'bundle', 'nsis', `LoL Diff_${version}_x64-setup.exe`);
const app = path.join(target, 'LoL Diff.exe');
const setupName = `LoLDiff-Setup-${version}.exe`;

// Earlier builds leave their files in target/ (an unsigned build keeps the previous .sig,
// `--debug` writes elsewhere), so only an installer and signature written by this run are released.
const builtNow = (file: string) => fs.existsSync(file) && fs.statSync(file).mtimeMs >= startedAt;
if (!builtNow(setup)) fail(`this build produced no installer at ${setup}`);
// Cargo does not rewrite an up-to-date program, so its age says nothing.
if (!fs.existsSync(app)) fail(`no program at ${app}`);

const files = [[setup, setupName], [app, 'LoL Diff.exe']];
if (builtNow(`${setup}.sig`)) files.push([`${setup}.sig`, `${setupName}.sig`]);

const out = path.join(root, 'release');
fs.mkdirSync(out, { recursive: true });
fs.rmSync(path.join(out, `${setupName}.sig`), { force: true });
console.log('\nrelease/ ready:');
for (const [from, name] of files) {
  fs.copyFileSync(from, path.join(out, name));
  console.log(`  ${name} (${fs.statSync(from).size} bytes)`);
}
