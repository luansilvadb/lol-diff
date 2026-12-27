import { test } from 'vitest';
import assert from 'node:assert';
import { fixture } from '../../helpers.ts';
import type { Draft } from '../../../src/core/lcu/types.ts';
import {
  championIds, currentDraft, draftInput, liveModel, manualModel, meanwhile, pointedAt, previewOf, sourceOf,
} from '../../../src/features/champSelect/draftModel.ts';
import type { ManualDraft } from '../../../src/features/champSelect/types.ts';

const byHand = (over: Partial<ManualDraft> = {}): ManualDraft => ({
  myTeam: [null, null, null, null, null], theirTeam: [null, null, null, null, null],
  myBans: [null, null, null, null, null], theirBans: [null, null, null, null, null],
  myRole: 'MIDDLE', opponent: null, ...over,
});

const select = (over: object = {}) => fixture<Draft>({
  myTeam: [{ cellId: 0, championId: 'Ahri', role: 'MIDDLE', isMe: true }, { cellId: 1, championId: null, hoverId: 'Lux', role: 'SUPPORT' }],
  theirTeam: [{ cellId: 5, championId: 'Zed' }], allyRoles: {}, enemyRoles: { 5: 'MIDDLE' },
  bans: ['Yasuo'], myTeamBans: ['Yasuo'], theirTeamBans: [], ...over,
});

test('without a choice the screen follows the client', () => {
  assert.deepStrictEqual([sourceOf(null, true), sourceOf(null, false), sourceOf('manual', true), sourceOf('live', false)], ['live', 'manual', 'manual', 'live']);
});

test('a live draft keeps the client role, shows intents and five ban places per team', () => {
  const model = liveModel(select(), byHand({ myRole: 'TOP' }));

  assert.deepStrictEqual([model.myRole, model.roleFixed], ['MIDDLE', true]);
  assert.deepStrictEqual([model.allies[1].championId, model.allies[1].hovering], ['Lux', true]);
  assert.deepStrictEqual([model.enemies[0].role, model.enemies[0].inferred], ['MIDDLE', true]);
  assert.deepStrictEqual([model.allyBans, model.enemyBans], [['Yasuo', null, null, null, null], [null, null, null, null, null]]);
});

test('without assigned roles the player takes the role chosen and allies are deduced', () => {
  const session = select({ myTeam: [{ cellId: 0, championId: 'Ahri', role: null, isMe: true }, { cellId: 1, championId: 'Lux', role: null }], allyRoles: { 1: 'SUPPORT' } });
  const model = liveModel(session, byHand({ myRole: 'TOP' }));

  assert.deepStrictEqual([model.myRole, model.roleFixed, model.allies[0].role, model.allies[0].inferred], ['TOP', false, 'TOP', false]);
  assert.deepStrictEqual([model.allies[1].role, model.allies[1].inferred], ['SUPPORT', true]);
});

test('by hand each slot is a lane, the player holds their lane and both ban lists count', () => {
  const model = manualModel(byHand({ myRole: 'JUNGLE', myBans: ['Zed', null, null, null, null], theirBans: ['Zed', 'Lux', null, null, null] }));

  assert.deepStrictEqual(model.allies.map((a) => [a.role, a.isMe])[1], ['JUNGLE', true]);
  assert.deepStrictEqual([model.live, model.enemies[4].role, model.bans], [false, 'SUPPORT', ['Zed', 'Lux']]);
});

test('the draft on screen is the client one, the one by hand, or none', () => {
  const state = { ...byHand(), source: null, preview: null };

  assert.deepStrictEqual([currentDraft(select(), state).source, currentDraft(null, state).source], ['live', 'manual']);
  assert.strictEqual(currentDraft(null, { ...state, source: 'live' }).model, null);
});

test('the engine reads each seat as champion, role and whose it is', () => {
  const input = draftInput(liveModel(select(), byHand()), 'Zed');

  assert.deepStrictEqual(input.allies, [{ championId: 'Ahri', role: 'MIDDLE', isMe: true, hovering: false }]);
  assert.deepStrictEqual(input.enemies, [{ championId: 'Zed', role: 'MIDDLE', isMe: false, hovering: false }]);
  assert.deepStrictEqual([input.live, input.bans, input.myRole, input.marked], [true, ['Yasuo'], 'MIDDLE', 'Zed']);
});

test('a counter clicked in champion select is not in focus in the draft by hand', () => {
  assert.equal(previewOf(liveModel(select(), byHand()), 'Lux'), 'Lux');
  assert.equal(previewOf(manualModel(byHand()), 'Lux'), null);
});

const me = { cellId: 0, championId: null, hoverId: null, role: 'MIDDLE', isMe: true };
const enemy = (championId: string | null, hoverId: string | null = null) => ({ theirTeam: [{ cellId: 5, championId, hoverId }] });

test('a champion only pointed at is shown and is not asked about, but for the player\'s own', () => {
  const model = liveModel(select({ ...enemy(null, 'Zed'), myTeam: [{ ...me, hoverId: 'Ahri' }, { cellId: 1, championId: null, hoverId: 'Lux', role: 'SUPPORT' }] }), byHand());
  const input = draftInput(model, null);

  assert.deepStrictEqual([...model.allies, ...model.enemies].map((m) => [m.championId, m.hovering]), [['Ahri', true], ['Lux', true], ['Zed', true]]);
  assert.deepStrictEqual([input.allies.map((a) => a.championId), input.enemies], [['Ahri'], []]);
  assert.deepStrictEqual([championIds(model.enemies), [...pointedAt(model)]], [[], ['Lux', 'Zed']]);
});

test('pointing at a champion leaves the question as it was with the seat empty', () => {
  const asked = (over: object) => draftInput(liveModel(select(over), byHand()), null);

  assert.deepStrictEqual(asked({ ...enemy(null, 'Zed'), enemyRoles: { 5: 'MIDDLE' } }), asked({ ...enemy(null), enemyRoles: {} }));
  assert.notDeepStrictEqual(asked(enemy('Zed')), asked(enemy(null)));
});

test('the player confirming the champion they pointed at asks nothing new', () => {
  const asked = (seat: object) => draftInput(liveModel(select({ myTeam: [{ ...me, ...seat }] }), byHand()), null);

  assert.deepStrictEqual(asked({ championId: 'Ahri', locked: true }), asked({ hoverId: 'Ahri', locked: false }));
});

test('until its answer comes a champion just confirmed is still drawn as pointed at, and the rest stands', () => {
  const [answered, now] = [enemy(null, 'Yasuo'), enemy('Zed')].map((team) => liveModel(select(team), byHand()));
  const traded = liveModel(select({ myTeam: [{ ...me, championId: 'Lux' }] }), byHand());

  assert.deepStrictEqual(meanwhile(answered, now).enemies.map((m) => [m.championId, m.hovering]), [['Zed', true]]);
  assert.strictEqual(meanwhile(now, traded).allies[0].championId, 'Ahri');
  assert.strictEqual(meanwhile(manualModel(byHand()), now).enemies[0].championId, null);
});
