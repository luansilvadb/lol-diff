import { test } from 'vitest';
import assert from 'node:assert';
import { fixture } from '../../helpers.ts';
import type { Draft } from '../../../src/core/lcu/types.ts';
import type { GameData } from '../../../src/features/database/index.ts';
import { counterQuery, draftGuideQuery, liveModel, manualModel, opponentOf, previewOf, sourceOf, teamQuery } from '../../../src/features/champSelect/draftModel.ts';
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

const data = fixture<GameData>({ champ: (id: string) => ({ Zed: { positionRates: { MIDDLE: 0.9 } }, Teemo: { positionRates: { TOP: 1 } } }[id]) });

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

test('by hand the lane opponent is whoever holds the slot of the player lane', () => {
  const model = manualModel(byHand({ theirTeam: ['Teemo', null, 'Zed', null, null], opponent: 'Teemo' }));

  assert.equal(opponentOf(data, model, 'Teemo'), 'Zed');
});

test('live the marked enemy wins; a guess off its lane waits for the full team', () => {
  const offRole = liveModel(select({ theirTeam: [{ cellId: 5, championId: 'Teemo' }] }), byHand());

  assert.equal(opponentOf(data, offRole, null), null);
  assert.equal(opponentOf(data, offRole, 'Teemo'), 'Teemo');
  assert.equal(opponentOf(data, liveModel(select(), byHand()), 'Darius'), 'Zed');
});

test('counter query keeps the player champion as a candidate and drops picks and bans', () => {
  const query = counterQuery(liveModel(select(), byHand()), 'Zed');

  assert.deepStrictEqual([query.excludeIds, query.allyIds, query.enemyIds, query.useClient], [['Lux', 'Zed', 'Yasuo'], [], ['Zed'], true]);
});

test('team notes are written for the champion given, beside the other allies', () => {
  const query = teamQuery(liveModel(select(), byHand()), 'Orianna');

  assert.deepStrictEqual([query.me, query.allies], [{ championId: 'Orianna', role: 'MIDDLE' }, [{ championId: 'Lux', role: 'SUPPORT' }]]);
});

test('the rune guide asks about the recommended keystone and the lane opponent', () => {
  const model = manualModel(byHand());

  assert.deepStrictEqual(draftGuideQuery(fixture({ runes: { selectedPerkIds: [8112, 1] } }), model, 'Zed'), { keystones: [8112], enemies: [{ championId: 'Zed', role: 'MIDDLE' }] });
  assert.deepStrictEqual(draftGuideQuery(fixture({ runes: null }), model, null), { keystones: [], enemies: [] });
});

test('a counter clicked in champion select is not in focus in the draft by hand', () => {
  assert.equal(previewOf(liveModel(select(), byHand()), 'Lux'), 'Lux');
  assert.equal(previewOf(manualModel(byHand()), 'Lux'), null);
});
