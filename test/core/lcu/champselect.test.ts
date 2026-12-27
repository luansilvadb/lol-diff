// Practice Tool and custom games: no assigned roles and possibly no enemies at all; the Draft,
// loading screen and match features still answer. And which champions of a draft are confirmed, by
// what the client says of each pick (needs `npm run fetch-data`).
import { test } from 'vitest';
import assert from 'node:assert';
import { loadDatabase } from '../../helpers.ts';
import { allyPicks, normalizeSession } from '../../../src/core/lcu/champselect.ts';
import { ClientSelect } from './clientSelect.ts';

const db = loadDatabase();
const keyOf = (id) => Number(db.byId[id].key);

// Champion select of the Practice Tool: the player alone, no assigned position, no enemies.
const practiceSelect = { localPlayerCellId: 0, myTeam: [{ cellId: 0, championId: keyOf('Ahri'), assignedPosition: '' }], theirTeam: [], actions: [] };

test('a champion select without assigned positions gives members without a role', () => {
  const draft = normalizeSession(practiceSelect, db);

  assert.deepStrictEqual([draft.myTeam[0].role, draft.myTeam[0].isMe, draft.theirTeam.length], [null, true, 0]);
});

const banAction = (actorCellId: number, champion: string, extra = {}) =>
  ({ type: 'ban', actorCellId, completed: true, championId: keyOf(champion), ...extra });
const banSelect = (session: object) => normalizeSession({
  localPlayerCellId: 0, myTeam: [{ cellId: 0 }, { cellId: 1 }], theirTeam: [{ cellId: 5 }], ...session,
}, db);

test('bans are split by team, by the action side or else the cell that banned', () => {
  const draft = banSelect({
    actions: [[banAction(0, 'Ahri', { isAllyAction: true }), banAction(5, 'Zed', { isAllyAction: false })], [banAction(1, 'Lux'), banAction(5, 'Yasuo')]],
  });

  assert.deepStrictEqual([draft.myTeamBans, draft.theirTeamBans], [['Ahri', 'Lux'], ['Zed', 'Yasuo']]);
  assert.deepStrictEqual(draft.bans, ['Ahri', 'Lux', 'Zed', 'Yasuo']);
});

test('the bans listed by the session join their team once, and open actions do not count', () => {
  const draft = banSelect({
    actions: [[banAction(0, 'Ahri'), banAction(1, 'Lux', { completed: false })]],
    bans: { myTeamBans: [keyOf('Ahri'), keyOf('Lux')], theirTeamBans: [keyOf('Zed'), 0] },
  });

  assert.deepStrictEqual([draft.myTeamBans, draft.theirTeamBans], [['Ahri', 'Lux'], ['Zed']]);
});

// A team with a mid laner first and the player third, still picking.
const allies = (positions: string[] = []) => normalizeSession({
  localPlayerCellId: 2, theirTeam: [], actions: [],
  myTeam: ['Annie', 'LeeSin', null, 'Jinx', 'Thresh'].map((id, cellId) => ({ cellId, championId: id ? keyOf(id) : 0, assignedPosition: positions[cellId] ?? '' })),
}, db).myTeam;

test('the player holds the chosen lane in what the lanes are deduced from', () => {
  const picks = allyPicks(allies(), 'MIDDLE');

  assert.deepStrictEqual(picks.map((p) => p.role), [null, null, 'MIDDLE', null, null]);
  assert.deepStrictEqual(picks.map((p) => p.championId), ['Annie', 'LeeSin', null, 'Jinx', 'Thresh']);
});

test('the lanes the client assigned stand, whatever the player chose', () => {
  const picks = allyPicks(allies(['top', 'jungle', 'middle', 'bottom', 'utility']), 'SUPPORT');

  assert.deepStrictEqual(picks.map((p) => p.role), ['TOP', 'JUNGLE', 'MIDDLE', 'BOTTOM', 'SUPPORT']);
});

test('a client lane equal to the one chosen by an unassigned player is deduced again', () => {
  const picks = allyPicks(allies(['middle']), 'MIDDLE');

  // Sent without a role, so the engine gives that ally another lane than the player's.
  assert.deepStrictEqual(picks.map((p) => p.role), [null, null, 'MIDDLE', null, null]);
});

const seatsOf = (select: ClientSelect) => {
  const { myTeam, theirTeam } = normalizeSession(select.session(), db)!;
  return Object.fromEntries([...myTeam, ...theirTeam].filter((m) => m.championId || m.hoverId).map((m) => [m.cellId, [m.championId, m.hoverId]]));
};

test('a champion in a seat whose pick is still open is only pointed at, on either team', () => {
  const select = new ClientSelect(db, 2);
  select.intend(1, 'LeeSin');
  select.point(0, 'Garen');
  select.point(5, 'Darius');

  assert.deepStrictEqual(seatsOf(select), { 0: [null, 'Garen'], 1: [null, 'LeeSin'], 5: [null, 'Darius'] });

  select.confirm(0, 'Garen');
  select.confirm(5, 'Teemo');

  assert.deepStrictEqual(seatsOf(select), { 0: ['Garen', null], 1: [null, 'LeeSin'], 5: ['Teemo', null] });
});

test('in their turn the champion pointed at counts over the one meant before it', () => {
  const select = new ClientSelect(db, 2);
  select.intend(0, 'Garen');
  select.point(0, 'Malphite');

  assert.deepStrictEqual(seatsOf(select), { 0: [null, 'Malphite'] });
});

test('champions traded after their picks are confirmed where they went', () => {
  const select = new ClientSelect(db, 2);
  select.confirm(0, 'Garen');
  select.confirm(1, 'LeeSin');
  select.trade(0, 1);

  assert.deepStrictEqual(seatsOf(select), { 0: ['LeeSin', null], 1: ['Garen', null] });
});

test('without picks to wait for, as in a mode without a draft, whoever is in a seat is confirmed', () => {
  const draft = normalizeSession({ ...practiceSelect, theirTeam: [{ cellId: 5, championId: keyOf('Zed') }] }, db)!;

  assert.deepStrictEqual([...draft.myTeam, ...draft.theirTeam].map((m) => [m.championId, m.hoverId]), [['Ahri', null], ['Zed', null]]);
});
