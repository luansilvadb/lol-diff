// Which polls and answers of a match become a moment.
import { test } from 'vitest';
import assert from 'node:assert';
import { adviceKey, advisedOf } from '../../../../src/core/history/moments/advised.ts';
import { MomentLog } from '../../../../src/core/history/moments/MomentLog.ts';
import type { MomentContext } from '../../../../src/core/history/moments/types.ts';
import type { PlayingGame } from '../../../../src/core/live/types.ts';
import { answer, db, held, identities, item, questionOf, ranked, withEnemy } from './games.ts';

const context: MomentContext = { release: 1, revision: 1, pages: null };
const [phage, cleaver, boots] = [item('Phage'), item('Black Cleaver'), item("Sorcerer's Shoes")];

function started(items = [phage]) {
  const log = new MomentLog(held(600, items), { app: '1.0.0', patch: '16.24.1' });
  const poll = (game: PlayingGame) => log.poll(db, game, ranked)?.why ?? null;
  return { log, poll, first: poll(held(600, items)) };
}

test('buying, selling and undoing a purchase each make a moment; moving items around does not', () => {
  const { poll, first } = started();

  assert.deepStrictEqual(first, ['start']);
  assert.strictEqual(poll(held(603, [phage])), null);
  assert.deepStrictEqual(poll(held(606, [phage, boots])), ['items']);
  // Undone, then bought again.
  assert.deepStrictEqual(poll(held(609, [phage])), ['items']);
  assert.deepStrictEqual(poll(held(612, [phage, boots])), ['items']);
  assert.strictEqual(poll(held(615, [boots, phage])), null);
  // Sold.
  assert.deepStrictEqual(poll(held(618, [boots])), ['items']);
});

test('another player finishing a legendary or boots makes a moment, a component does not', () => {
  const { poll } = started();
  const quiet = withEnemy(held(603, [phage]), [phage]);
  poll(quiet);

  assert.strictEqual(poll(withEnemy(held(606, [phage]), [phage, item('Long Sword')])), null);
  assert.deepStrictEqual(poll(withEnemy(held(609, [phage]), [cleaver])), ['finished']);
  assert.deepStrictEqual(poll(withEnemy(held(612, [phage]), [cleaver, boots])), ['finished']);
});

test('two quiet minutes make a moment', () => {
  const { poll } = started();

  assert.strictEqual(poll(held(719, [phage])), null);
  assert.deepStrictEqual(poll(held(720, [phage])), ['interval']);
  assert.strictEqual(poll(held(723, [phage])), null);
});

const teller = (log: MomentLog) =>
  (game: PlayingGame, moment: ReturnType<MomentLog['poll']>, order: number[], missing?: number, buildGold = 500) =>
    log.advise(game, moment, advisedOf(answer(order, order[0], missing), buildGold), context);

test('an answer joins the moment of its poll; a changed recommendation makes one, a repeated one does not', () => {
  const { log, poll } = started();
  const advise = teller(log);

  advise(held(600, [phage]), log.data.moments[0], [cleaver]);
  assert.deepStrictEqual([log.data.moments.length, log.data.moments[0].why], [1, ['start', 'advice']]);

  const later = held(603, [phage]);
  poll(later);
  assert.strictEqual(advise(later, null, [cleaver], 40), null);
  assert.deepStrictEqual(advise(later, null, [boots])?.why, ['advice']);
  // Back to the first answer: the screen changed again, and the file says so.
  assert.deepStrictEqual(advise(later, null, [cleaver])?.why, ['advice']);
  assert.strictEqual(advise(later, null, [cleaver]), null);
  assert.deepStrictEqual(log.data.moments.map((m) => m.advice?.order), [[cleaver], [boots], [cleaver]]);

  // After a purchase the answer is kept, changed or not.
  const bought = held(606, [phage, boots]);
  const moment = log.poll(db, bought, ranked);
  advise(bought, moment, [cleaver]);
  assert.deepStrictEqual([moment!.why, moment!.advice?.order], [['items'], [cleaver]]);
  assert.strictEqual(log.data.contexts.length, 1);
});

test('the same answer asked with other gold is not recorded again, but the next moment keeps that gold', () => {
  const { log, poll } = started();
  const advise = teller(log);
  advise(held(600, [phage]), log.data.moments[0], [cleaver]);

  poll(held(603, [phage]));
  assert.strictEqual(advise(held(603, [phage]), null, [cleaver], 40, 800), null);
  const bought = held(606, [phage, boots]);
  const moment = log.poll(db, bought, ranked)!;
  assert.deepStrictEqual([moment.advice, moment.buildGold], [undefined, 800]);

  // Its own answer takes the place of that note.
  advise(bought, moment, [cleaver], 40, 900);
  assert.deepStrictEqual([moment.buildGold, moment.advice?.buildGold], [undefined, 900]);
});

test('every part of a recommendation but the gold missing makes it another one', () => {
  const asked = questionOf(held(600, [phage]));
  const told = advisedOf(answer([cleaver], cleaver, 100, asked), 500);
  const { main } = told.now;

  assert.strictEqual(adviceKey({ ...told, question: { ...asked, minute: 11 } }), adviceKey(told));
  assert.strictEqual(adviceKey({ ...told, buildGold: 900, now: { ...told.now, main: { ...main!, missing: 1 } } }), adviceKey(told));
  for (const other of [
    { ...told, now: { ...told.now, others: [boots] } }, { ...told, now: { ...told.now, main: { ...main!, cost: 1 } } },
    { ...told, boots: { ...told.boots!, upgrade: 1 } },
  ]) assert.notStrictEqual(adviceKey(other), adviceKey(told));
});

test('a recommendation keeps the question its items answer, whole', () => {
  const { log } = started();
  const asked = questionOf(held(600, [phage]), [cleaver]);
  log.advise(held(600, [phage]), log.data.moments[0], advisedOf(answer([cleaver], cleaver, 100, asked), 500), context);

  assert.deepStrictEqual(log.data.moments[0].advice?.question, asked);
});

test('the file says which match it is and nothing of who played it', () => {
  const { log } = started();

  const { match } = log.data;
  assert.deepStrictEqual([match.championId, match.team, match.role, match.mode, match.queueId], ['Ahri', 'ORDER', 'MIDDLE', 'rankedSolo', 420]);
  const text = JSON.stringify(log.data);
  assert.ok(identities().length > 10);
  for (const identity of identities()) assert.ok(!text.includes(identity), identity);
  assert.ok(!text.includes('#') && !text.includes('puuid') && !text.includes('"name"'));
});
