// What the champion select screen asks the engine, and the draft it draws the answer over.
import { test } from 'vitest';
import assert from 'node:assert';
import { StaleBase, type EngineService } from '../../../src/features/builds/index.ts';
import { draftQuestion, drawnOver, type Asked, type DraftScreen } from '../../../src/features/champSelect/draftScreen.ts';
import type { DraftModel } from '../../../src/features/champSelect/types.ts';
import type { GameData } from '../../../src/features/database/index.ts';
import { fixture } from '../../helpers.ts';

const data = fixture<GameData>({ champ: (id: string | null) => (id ? { key: 103, id } : null) });
const model = fixture<DraftModel>({
  live: false, allies: [{ cellId: 2, championId: 'Ahri', role: 'MIDDLE', isMe: true }], enemies: [], bans: [], myRole: 'MIDDLE',
});
const asked: Asked = { source: 'manual', model, marked: null, preview: null };
const picks = (...ids: string[]) => ids.map((id) => ({ id, score: 1, measured: null, reasons: [] }));

// An engine that suggests Zed and then Lux. `during` is what happens while the focus is on its way.
function asking(during = (_change: () => void) => {}) {
  let depends = 'before';
  const engine = fixture<EngineService>({
    depends: () => depends,
    draftBoard: async () => ({ opponent: 'Zed', all: picks('Zed', 'Lux') }),
    draftFocus: async (_input: unknown, focus: string) => {
      during(() => { depends = 'after'; });
      return { pick: null, build: { championId: focus }, buildError: null };
    },
  });
  return { engine, question: draftQuestion(engine, data, asked) };
}

test('the answer has the build of the champion in focus and the draft it is about', async () => {
  const { question } = asking();

  assert.deepStrictEqual(await question.ask(undefined), {
    pick: null, build: { championId: 'Ahri' }, buildError: null, source: 'manual', model, opponent: 'Zed', all: picks('Zed', 'Lux'), mine: 'Ahri', focus: 'Ahri',
  });
});

test('the list keeps its order from one pick to the next, and starts again for another lane', async () => {
  const { question } = asking();
  const before = (myRole: string) => fixture<DraftScreen>({ source: 'manual', model: { ...model, myRole }, all: picks('Lux', 'Zed') });
  const listed = async (on: DraftScreen) => (await question.ask(on)).all.map((pick) => pick.id);

  assert.deepStrictEqual(await listed(before('MIDDLE')), ['Lux', 'Zed']);
  assert.deepStrictEqual(await listed(before('TOP')), ['Zed', 'Lux']);
});

test('a board and a focus worked out over different data are dropped', async () => {
  const { question } = asking((change) => change());

  await assert.rejects(question.ask(undefined), StaleBase);
});

test('every input makes another question', () => {
  const { engine, question } = asking();
  const changed: Partial<Asked>[] = [{ source: 'live' }, { model: { ...model, myRole: 'TOP' } }, { marked: 'Zed' }, { championId: 'Lux' }];

  for (const change of changed) assert.notStrictEqual(draftQuestion(engine, data, { ...asked, ...change }).key, question.key);
});

test('what the engine is not asked about makes no other question: who points, who locked, which spells', () => {
  const { engine, question } = asking();
  const pointing = { cellId: 7, championId: 'Zed', role: 'MIDDLE', hovering: true };
  const same = fixture<DraftModel>({ ...model, allies: [{ ...model.allies[0], locked: true, spells: [4, 14] }], enemies: [pointing] });

  assert.strictEqual(draftQuestion(engine, data, { ...asked, model: same }).key, question.key);
});

test('a champion somebody else points at is drawn at once and is no suggestion, with no other question', () => {
  const live = (...enemies: object[]) => fixture<DraftModel>({ ...model, live: true, enemies });
  const pointing = live({ cellId: 7, championId: 'Zed', role: 'MIDDLE', hovering: true });
  const screen = fixture<DraftScreen>({ model: live({ cellId: 7, championId: null, role: null }), all: picks('Zed', 'Lux', 'Ahri') });

  for (const old of [false, true]) {
    const drawn = drawnOver(pointing, screen, old);
    assert.deepStrictEqual([drawn.model.enemies, drawn.all.map((pick) => pick.id)], [pointing.enemies, ['Lux', 'Ahri']], `old: ${old}`);
  }
});
