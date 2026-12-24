// Temporary: proves that the Rust builder (src-tauri/crates/gamedata-builder) writes the same
// database as the TypeScript one from the same inputs. It goes away together with the TypeScript
// builder. `npm run parity`; delete src-tauri/target/parity to fetch the sources again.
import fs from 'node:fs';
import path from 'node:path';
import { buildDatabase, type BuilderIo } from '../src/core/data/builder/buildDatabase.ts';
import { DATA_LOCALES } from '../src/core/data/locales.ts';
import { main, root, run } from './lib/run.ts';

const work = path.join(root, 'src-tauri', 'target', 'parity');
const inputs = path.join(work, 'inputs');
const tsOut = path.join(work, 'ts');
const rustOut = path.join(work, 'rust');
const tsIcons = path.join(work, 'ts-icons.json');
const rustIcons = path.join(work, 'rust-icons.json');
const failedSources: string[] = [];

function write(file: string, data: string | Uint8Array) {
  fs.mkdirSync(path.dirname(file), { recursive: true });
  fs.writeFileSync(file, data);
}

// The layout the Rust builder reads with --inputs: <host>/<path> of the URL.
async function getJson(url: string) {
  const file = path.join(inputs, url.replace(/^https:\/\//, ''));
  try {
    if (!fs.existsSync(file)) {
      const res = await fetch(url, { signal: AbortSignal.timeout(60_000) });
      if (!res.ok) throw new Error(`HTTP ${res.status}`);
      // Renamed into place so an interrupted run leaves no half file in the cache.
      write(`${file}.part`, new Uint8Array(await res.arrayBuffer()));
      fs.renameSync(`${file}.part`, file);
    }
    return JSON.parse(new TextDecoder().decode(fs.readFileSync(file)));
  } catch (e) {
    // The TypeScript builder swallows Meraki failures, which would compare two different inputs.
    failedSources.push(`${url}: ${(e as Error).message}`);
    throw e;
  }
}

const io: BuilderIo = {
  getJson,
  writeText: async (rel, text) => write(path.join(tsOut, rel), text),
  download: async (files) => {
    write(tsIcons, JSON.stringify(files.map(({ url, rel }) => ({ url, rel }))));
    return [];
  },
};

// Says whether the two texts are the same bytes; shows where they part when they are not.
function same(name: string, ts: Buffer, rust: Buffer): boolean {
  if (ts.equals(rust)) {
    console.log(`  identical  ${name} (${ts.length} bytes)`);
    return true;
  }
  let at = 0;
  while (at < ts.length && ts[at] === rust[at]) at++;
  const around = (b: Buffer) => b.subarray(Math.max(0, at - 80), at + 80).toString('utf8');
  console.log(`  DIFFERENT  ${name} at byte ${at}\n    ts:   ${around(ts)}\n    rust: ${around(rust)}`);
  return false;
}

async function compare() {
  for (const stale of [tsOut, rustOut, tsIcons, rustIcons]) fs.rmSync(stale, { recursive: true, force: true });
  const meta = await buildDatabase({ io });
  if (failedSources.length) throw new Error(`sources failed:\n  ${failedSources.join('\n  ')}`);
  run('cargo', ['run', '--quiet', '--manifest-path', 'src-tauri/Cargo.toml', '--package', 'gamedata-builder', '--',
    '--inputs', inputs, '--out', rustOut, '--no-icons', '--icon-list', rustIcons]);

  console.log(`\nPatch ${meta.version}: ${meta.champions} champions, ${meta.items} items (TypeScript)`);
  const files = ['champions.json', 'items.json', 'runes.json', 'summoners.json', ...Object.keys(DATA_LOCALES).map((l) => `texts/${l}.json`)];
  const results = files.map((f) => same(f, fs.readFileSync(path.join(tsOut, f)), fs.readFileSync(path.join(rustOut, f))));
  // builtAt is the one value that must differ: the clock of each run.
  const timeless = (dir: string) => Buffer.from(fs.readFileSync(path.join(dir, 'meta.json'), 'utf8')
    .replace(/"builtAt": "\d{4}-\d\d-\d\dT\d\d:\d\d:\d\d\.\d{3}Z"/, '"builtAt": "*"'));
  results.push(same('meta.json (but builtAt)', timeless(tsOut), timeless(rustOut)));
  results.push(same('icon list', fs.readFileSync(tsIcons), fs.readFileSync(rustIcons)));
  if (results.includes(false)) throw new Error('the Rust builder differs from the TypeScript one');
  console.log('Parity: the Rust builder matches the TypeScript one.');
}

compare().catch((e) => main(() => { throw e; }));
