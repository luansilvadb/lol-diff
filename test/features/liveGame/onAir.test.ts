// What a running match shows of the engine's answers: nothing before the items were worked out for
// this very match, and from then on a recommendation that only changes for another one, at once.
import { test } from 'vitest';
import assert from 'node:assert';
import type { PlayingGame } from '../../../src/core/live/types.ts';
import type { MatchAnswer, Progress } from '../../../src/core/recommendation/generatedTypes.ts';
import { NOTHING_YET, onAir, wantedRunes, type OnAir } from '../../../src/features/liveGame/gameModel.ts';
import { fixture } from '../../helpers.ts';
import { kitOf, workedOut } from '../builds/stages.ts';

const game = fixture<PlayingGame>({ me: { gold: 300 }, enemies: [{ championId: 'Zed' }, { championId: 'Vi' }] });
const [usual, first, second] = [1, 2, 3].map((n) => workedOut(n).items);

function told(progress: Progress, order: number[], { owned = [] as number[], failed = false } = {}): MatchAnswer {
  const { build } = kitOf('Ahri', 'MIDDLE', { ...workedOut(1), items: order });
  const steps = order.map((id) => ({ id, state: 'later', reasons: [{ key: 'build.why.team' }] }));
  const advice = { state: 'item', main: null, others: [] };
  return fixture<MatchAnswer>({ role: 'MIDDLE', opponent: 0, owned, build, fullIds: order, steps, advice, situational: [], items: { progress, failed } });
}
const order = ({ data }: OnAir) => data?.fullIds ?? null;
const running = (progress: Progress, ids: number[], more = {}, last: OnAir | null = null) => onAir(game, told(progress, ids, more), last);

test('rule 1: before the first recommendation of the match there is no build, but there is who the opponent is', () => {
  for (const step of ['quick', 'runes'] as const) {
    const shown = running(step, usual);
    assert.deepStrictEqual([order(shown), shown.found, shown.opp?.championId, shown.role], [null, NOTHING_YET.found, 'Zed', 'MIDDLE']);
  }
});

test('rule 1: the items come without a reason until every reason is known', () => {
  const reasons = ({ data }: OnAir) => [data!.steps, data!.build.core].flat().flatMap((item) => item.reasons).length;

  assert.deepStrictEqual([order(running('items', first)), reasons(running('items', first))], [first, 0]);
  assert.strictEqual(reasons(running('whole', first)), 9);
});

test('rule 2: the recommendation stays while the next one is worked out, with what was bought taken in, and changes at once', () => {
  const shown = running('whole', first);
  const bought = { owned: [first[0]] };
  const waiting = running('runes', first, bought, shown);
  assert.deepStrictEqual([order(waiting), waiting.data?.owned, waiting.found.again], [first, bought.owned, true]);

  const next = running('items', second, bought, waiting);
  assert.deepStrictEqual([order(next), next.found.again], [second, false]);
});

test('rule 2: the usual build never takes the place of a recommendation on screen', () => {
  const waiting = running('runes', usual, {}, running('whole', first));

  assert.deepStrictEqual([order(waiting), waiting.found.again], [first, true]);
});

test('rule 2: an answer without any item yet takes nothing away, unless everything was bought', () => {
  const shown = running('whole', first);

  assert.deepStrictEqual(order(running('quick', [], {}, shown)), first);
  assert.deepStrictEqual(order(running('quick', [], { owned: first }, shown)), []);
});

test('rule 2: what stays on screen is counted with the gold and the level of now', () => {
  const [main, other] = first;
  const rich = told('whole', first);
  const item = (id: number) => ({ id, cost: 1000, missing: 0, buy: { id: 1, cost: 400 }, reasons: [], stats: [] });
  const shown = onAir(game, { ...rich, advice: { ...rich.advice, main: item(main), others: [item(other)] }, nextSkill: { key: 'Q', level: 9 } }, null);

  const { data } = onAir(game, { ...told('runes', usual), nextSkill: { key: 'R', level: 11 } }, shown);
  const said = [data?.advice.main, data?.advice.others[0]].map((one) => [one?.id, one?.missing, one?.buy]);
  assert.deepStrictEqual([said, data?.nextSkill], [[[main, 700, null], [other, 700, null]], { key: 'R', level: 11 }]);
});

test('rule 3: a match whose build could not be worked out shows none, and still who the opponent is', () => {
  const lost = running('whole', usual, { failed: true }, running('whole', first));

  assert.deepStrictEqual([order(lost), lost.found.failed, lost.opp?.championId], [null, true, 'Zed']);
});

test('the runes of the match are only those worked out before it, never what the champion usually brings', () => {
  const page = (reason: string) => {
    const answer = told('whole', first);
    return wantedRunes({ ...answer, build: { ...answer.build, runes: { ...answer.build.runes!, reasons: [reason] } } });
  };
  assert.strictEqual(page('loadout.usual'), null);
  assert.ok(page('loadout.why.team')?.selectedPerkIds.length);
  assert.strictEqual(wantedRunes(null), null);
});
