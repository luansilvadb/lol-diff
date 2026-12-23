import { test } from 'vitest';
import assert from 'node:assert';
import { backTo, departing, nextTrail, visitOf, type Visit } from '../../../src/features/database/trail.ts';
import { fixture } from '../../helpers.ts';

const target = (championId: string | null, enemyId: string | null = null) => ({ championId, enemyId, role: null });
const draft: Visit = { name: 'draft', params: {} };
const library: Visit = { name: 'champions', params: {} };
const page = (id: string) => visitOf({ name: 'champion', params: { id } }, target(null));
const build = (id: string) => visitOf({ name: 'build', params: {} }, target(id));

test('the build route is the page of the target champion', () => {
  assert.strictEqual(build('Ahri').championId, 'Ahri');
  assert.strictEqual(page('Zed').championId, 'Zed');
});

test('a page being left keeps its own build target only', () => {
  assert.deepStrictEqual(departing(page('Ahri'), target('Ahri', 'Zed')).target, target('Ahri', 'Zed'));
  assert.strictEqual(departing(page('Ahri'), target('Lux')).target, undefined);
  assert.strictEqual(departing(draft, target('Ahri')).target, undefined);
});

test('from Draft to the build and back', () => {
  const trail = nextTrail([], draft, build('Ahri'));

  assert.deepStrictEqual(backTo(trail), draft);
  assert.deepStrictEqual(nextTrail(trail, build('Ahri'), draft), []);
});

test('champion pages stack, and going to the one below is going back', () => {
  const one = nextTrail([], library, page('Ahri'));
  const two = nextTrail(one, page('Ahri'), page('Zed'));

  assert.deepStrictEqual(two.map((v) => v.championId ?? v.name), ['champions', 'Ahri']);
  assert.deepStrictEqual(nextTrail(two, page('Zed'), page('Ahri')), one);
});

test('staying on a page adds nothing, and with no trail the way back is the Library', () => {
  assert.deepStrictEqual(nextTrail([library], page('Ahri'), build('Ahri')), [library]);
  assert.deepStrictEqual(backTo([]), library);
});

test('a screen that is not one of the app falls back to the Library', () => {
  assert.deepStrictEqual(backTo([fixture<Visit>({ name: 'gone', params: {} })]), library);
});
