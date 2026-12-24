// Temporary (the next task removes it with scripts/parity/): records requests and the
// TypeScript engine's answers for the Rust crate to compare against.
//   node scripts/parity-engine.ts <work>
// <work> holds db-current/ and db-new/ (copies of two databases). Writes <work>/parity/dbs/,
// <work>/parity/cases/ and the small sample in src-tauri/crates/engine/tests/data/.
import fs from 'node:fs';
import path from 'node:path';
import type { Db, RawDatabase } from '../src/core/data/types.ts';
import { oddBuilds, staticBuilds } from './parity/builds.ts';
import { counterCases, pageCases } from './parity/counters.ts';
import { bare, brokenRunes, cycles, holes, readRaw, save, slim } from './parity/databases.ts';
import { fuzz } from './parity/fuzz.ts';
import { games } from './parity/games.ts';
import { internalCases } from './parity/internals.ts';
import { knowledgeCases } from './parity/knowledge.ts';
import { shopCases, skillCases } from './parity/live.ts';
import { championIds } from './parity/pools.ts';
import { Random } from './parity/random.ts';
import { Recorder } from './parity/record.ts';
import { writeSample } from './parity/sample.ts';
import { teamCases } from './parity/team.ts';
import { threatCases } from './parity/threats.ts';

const SEED = 20261224;

// How many cases of each kind a database gets.
interface Size {
  champions: number;
  enemies: number;
  games: number;
  rich: number;
  steps: number;
  everyEnemy: boolean;
}

const REAL: Size = { champions: 999, enemies: 20, games: 500, rich: 2500, steps: 3000, everyEnemy: true };
const DAMAGED: Size = { champions: 60, enemies: 4, games: 40, rich: 200, steps: 400, everyEnemy: false };
const FUZZ: Size = { champions: 32, enemies: 3, games: 12, rich: 60, steps: 150, everyEnemy: false };

const work = path.resolve(process.argv[2] ?? '');
if (!process.argv[2]) throw new Error('Usage: node scripts/parity-engine.ts <work folder>');
const out = path.join(work, 'parity');
const tests = path.resolve(import.meta.dirname, '..', 'src-tauri', 'crates', 'engine', 'tests', 'data');
const rng = new Random(SEED);
const totals = new Map<string, number>();

function run(name: string, db: Db, size: Size) {
  const rec = new Recorder(path.join(out, 'cases', `${name}.jsonl`), name);
  const ctx = { db, rng };
  const champions = championIds(db).length > size.champions ? rng.sample(championIds(db), size.champions) : championIds(db);
  staticBuilds(ctx, rec, size.enemies, champions);
  oddBuilds(ctx, rec, Math.ceil(size.steps / 4));
  games(ctx, rec, size.games);
  counterCases(ctx, rec, size.rich, size.everyEnemy);
  pageCases(ctx, rec, Math.ceil(size.steps / 4));
  teamCases(ctx, rec, size.steps);
  shopCases(ctx, rec, size.steps);
  skillCases(ctx, rec, size.steps);
  threatCases(ctx, rec, Math.ceil(size.steps / 2));
  internalCases(ctx, rec, size.steps);
  if (name === 'current') knowledgeCases(rec);
  rec.close();
  for (const [fn, n] of rec.counts) totals.set(fn, (totals.get(fn) ?? 0) + n);
  console.log(name, [...rec.counts.values()].reduce((a, b) => a + b, 0));
}

const load = (name: string, raw: RawDatabase) => save(path.join(out, 'dbs', name), raw);

fs.mkdirSync(path.join(out, 'cases'), { recursive: true });
const current = readRaw(path.join(work, 'db-current'));
run('current', load('current', current), REAL);
const fresh = readRaw(path.join(work, 'db-new'));
run('new', load('new', fresh), REAL);
run('holes', load('holes', holes(rng, current)), DAMAGED);
run('bare', load('bare', bare(current)), DAMAGED);
run('cycles', load('cycles', cycles(rng, current)), DAMAGED);
for (const [name, raw] of brokenRunes(current)) run(name, load(name, raw), FUZZ);
for (let i = 0; i < 40; i++) run(`fuzz${i}`, load(`fuzz${i}`, fuzz(rng, current)), FUZZ);

console.log('total', [...totals.values()].reduce((a, b) => a + b, 0), Object.fromEntries([...totals].sort()));

// The sample: the same generators against the slim copy the crate's tests keep.
fs.mkdirSync(tests, { recursive: true });
const small = save(path.join(tests, 'db'), slim(fresh));
const rec = new Recorder(path.join(out, 'sample-all.jsonl'), 'db');
const ctx = { db: small, rng: new Random(SEED + 1) };
staticBuilds(ctx, rec, 2, ctx.rng.sample(championIds(small), 25));
oddBuilds(ctx, rec, 60);
games(ctx, rec, 8);
counterCases(ctx, rec, 60, false);
pageCases(ctx, rec, 60);
teamCases(ctx, rec, 80);
shopCases(ctx, rec, 80);
skillCases(ctx, rec, 80);
threatCases(ctx, rec, 60);
internalCases(ctx, rec, 80);
rec.close();
const budget = 1_000_000 - fs.readdirSync(path.join(tests, 'db')).reduce((s, f) => s + fs.statSync(path.join(tests, 'db', f)).size, 0);
console.log('sample', writeSample(path.join(out, 'sample-all.jsonl'), path.join(tests, 'sample.jsonl'), budget), 'budget', budget);
