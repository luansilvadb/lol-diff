// What is read of force.json: only proven lanes, and nothing of a file that is missing or strange.
import fs from 'node:fs';
import path from 'node:path';
import { test } from 'vitest';
import assert from 'node:assert';
import { ROLES, type Force } from '../../../src/core/data/types.ts';
import { GameData } from '../../../src/features/database/index.ts';
import { hasForce, peakOf, provenLanes, reachOf, standings } from '../../../src/features/force/standings.ts';
import { DATA_DIR, fixture, loadDatabase } from '../../helpers.ts';
import { champion, exampleForce } from './example.ts';

const db = loadDatabase();
const NO_TEXTS = { champions: {}, items: {}, runes: {}, summoners: {} };
const base = (force?: unknown) => new GameData(db, NO_TEXTS, (rel) => rel, 1, { force: force as Force });
const flat = (mean: number) => champion(mean, 0.5, [mean, mean, mean, mean]);
const file = (lanes: Force['lanes']): Force => ({ patch: '16.24', fights: 9, minutes: [10, 18, 26, 34], lanes });

test('a proven lane is listed from the strongest, each with its place and group', () => {
  const data = base(file({ top: { proven: true, champions: { Garen: flat(-1), Quinn: flat(3), Riven: flat(0.2) } } }));

  assert.deepStrictEqual(standings(data, 'TOP').map(({ id, place, tier }) => [id, place, tier]),
    [['Quinn', 1, 'broken'], ['Riven', 2, 'average'], ['Garen', 3, 'worst']]);
  assert.deepStrictEqual(provenLanes(data), ['TOP']);
});

test('a lane that was not proven has no list, whatever the file says of it', () => {
  const champions = { Garen: flat(3) };
  const data = base(file({ top: { proven: false, champions }, jungle: { proven: true, champions: {} }, middle: fixture({ proven: 'yes', champions }) }));

  for (const role of ['TOP', 'JUNGLE', 'MIDDLE', 'BOTTOM', 'SUPPORT'] as const) assert.deepStrictEqual(standings(data, role), [], role);
  assert.strictEqual(hasForce(data), false);
});

test('without the file, or with one of another shape, there is nothing to show', () => {
  const whole = exampleForce(db.champions, ['TOP']);
  assert.strictEqual(hasForce(base(whole)), true);

  for (const strange of [undefined, null, {}, [], { ...whole, lanes: undefined }, { ...whole, minutes: undefined }, { ...whole, minutes: [10, 20] }]) {
    assert.strictEqual(hasForce(base(strange)), false, JSON.stringify(strange)?.slice(0, 60));
  }
});

test('a champion the base does not know, or without its four moments, is left out', () => {
  const short = champion(2, 0.5, [2, 2]);
  const data = base(file({ top: { proven: true, champions: { Nobody: flat(9), Riven: short, Quinn: fixture({ mean: 'a lot' }), Garen: flat(1) } } }));

  assert.deepStrictEqual(standings(data, 'TOP').map(({ id, place }) => [id, place]), [['Garen', 1]]);
});

test('one scale holds every moment of the lane, with its margin in the chart, and is never too short', () => {
  const lane = [flat(1), champion(3, 1, [6, 3, -7, 3])];
  assert.deepStrictEqual([reachOf(lane), peakOf(lane)], [9, 7]);
  for (const alike of [[flat(1)], []]) assert.deepStrictEqual([reachOf(alike), peakOf(alike)], [4, 4]);
});

const REAL = path.join(DATA_DIR, 'force.json');

// The screen never reads a lane under another name: its list, or the whole tab, would go unnoticed.
test.skipIf(!fs.existsSync(REAL))('the force.json of the base names only the lanes the screen reads', () => {
  const { lanes } = JSON.parse(fs.readFileSync(REAL, 'utf8')) as Force;
  const read: string[] = ROLES.map((role) => role.toLowerCase());

  assert.deepStrictEqual(Object.keys(lanes).filter((name) => !read.includes(name)), []);
});
