// What the champion select screen asks the engine, and the details window opened while its answer
// is still being worked out.
import { test, vi } from 'vitest';
import assert from 'node:assert';
import { act } from 'react';
import { useEngine } from '../../../src/features/builds/hooks/useEngine.ts';
import { EngineService, prepare, StaleBase } from '../../../src/features/builds/index.ts';
import { draftQuestion, drawnOver, type Asked, type DraftScreen } from '../../../src/features/champSelect/draftScreen.ts';
import type { DraftModel } from '../../../src/features/champSelect/types.ts';
import type { GameData } from '../../../src/features/database/index.ts';
import { ServiceRegistry } from '../../../src/shared/hooks/services.tsx';
import { fixture } from '../../helpers.ts';
import { deferred, renderHook } from '../../renderHook.ts';
import { answered, fakeEngine, WHOLE } from '../builds/fakeEngine.ts';

const data = fixture<GameData>({ champ: (id: string | null) => (id ? { key: 103, id } : null) });
const model = fixture<DraftModel>({
  live: false, allies: [{ cellId: 2, championId: 'Ahri', role: 'MIDDLE', isMe: true }], enemies: [], bans: [], myRole: 'MIDDLE',
});
const asked: Asked = { source: 'manual', model, marked: null, preview: null };
const kit = (name: string, championId = 'Ahri') => ({ build: { championId, order: [], name } });
const last = (focus: string) => fixture<DraftScreen>({ focus, kit: kit('on screen', focus), items: WHOLE });

function asking(focus: (partial: (answer: unknown) => void) => unknown) {
  let depends = 'before';
  const engine = fixture<EngineService>({
    depends: () => depends,
    draftBoard: async () => ({ opponent: 'Zed', all: [] }),
    draftFocus: async (_input: unknown, _focus: unknown, _by: unknown, partial: (answer: unknown) => void) => focus(partial),
  });
  return { engine, question: draftQuestion(engine, data, asked), change: () => { depends = 'after'; } };
}

test('rule 2: while the new kit is not ready the one of the same champion stays, and another\'s does not', async () => {
  const { question } = asking((partial) => { partial({ kit: kit('usual'), items: { progress: 'quick', failed: false } }); return { kit: kit('new'), items: WHOLE }; });
  const published: DraftScreen[] = [];
  const screen = await question.ask((part) => published.push(part), last('Ahri'));
  await question.ask((part) => published.push(part), last('Lux'));

  assert.deepStrictEqual(published.map((part) => part.kit), [kit('on screen'), null]);
  assert.deepStrictEqual([screen.kit, screen.focus, screen.mine, screen.opponent, screen.model], [kit('new'), 'Ahri', 'Ahri', 'Zed', model]);
});

test('the list keeps its order from one pick to the next, and starts again for another lane', async () => {
  const points = (scores: Record<string, number>) => Object.entries(scores).map(([id, score]) => ({ id, score, measured: null, reasons: [] }));
  const engine = fixture<EngineService>({
    depends: () => '', draftFocus: async () => ({ kit: null, items: WHOLE }), draftBoard: async () => ({ opponent: null, all: points({ Zed: 1.4, Lux: 1.2 }) }),
  });
  const before = (myRole: string) => fixture<DraftScreen>({ source: 'manual', model: { ...model, myRole }, items: WHOLE, all: points({ Lux: 1.3, Zed: 1 }) });
  const listed = async (on: DraftScreen) => (await draftQuestion(engine, data, asked).ask(() => {}, on)).all.map((pick) => pick.id);

  assert.deepStrictEqual(await listed(before('MIDDLE')), ['Lux', 'Zed']);
  assert.deepStrictEqual(await listed(before('TOP')), ['Zed', 'Lux']);
});

test('rule 3: a kit that could not be worked out is told as failed, and is not kept as an answer', async () => {
  vi.spyOn(console, 'error').mockImplementation(() => {});
  const { question } = asking(() => ({ kit: null, kitError: 'no build', items: WHOLE }));
  const screen = await question.ask(() => {}, last('Ahri'));

  assert.deepStrictEqual([screen.kit, screen.items.failed, question.failed!(screen)], [null, true, true]);
  vi.restoreAllMocks();
});

test('a board and a focus worked out over different data are dropped', async () => {
  const { question, change } = asking(() => { change(); return { kit: null, items: WHOLE }; });

  await assert.rejects(question.ask(() => {}, undefined), StaleBase);
});

test('the screen\'s answer also serves the details of its focus, and every input makes another question', () => {
  const { engine, question } = asking(() => null);
  const details = draftQuestion(engine, data, { ...asked, championId: 'Ahri' });

  assert.deepStrictEqual(question.alsoFor!(fixture<DraftScreen>({ focus: 'Ahri' })), [details.key]);
  assert.deepStrictEqual(details.alsoFor!(fixture<DraftScreen>({ focus: 'Ahri' })), []);
  const changed: Partial<Asked>[] = [{ source: 'live' }, { model: { ...model, myRole: 'TOP' } }, { marked: 'Zed' }, { championId: 'Lux' }];
  for (const change of changed) assert.notStrictEqual(draftQuestion(engine, data, { ...asked, ...change }).key, question.key);
});

test('what the engine is not asked about makes no other question: who points, who locked, which spells', () => {
  const { engine, question } = asking(() => null);
  const pointing = { cellId: 7, championId: 'Zed', role: 'MIDDLE', hovering: true };
  const same = fixture<DraftModel>({ ...model, allies: [{ ...model.allies[0], locked: true, spells: [4, 14] }], enemies: [pointing] });

  assert.strictEqual(draftQuestion(engine, data, { ...asked, model: same }).key, question.key);
});

test('a champion somebody else points at is drawn at once and is no suggestion, with no other question', () => {
  const points = ['Zed', 'Lux', 'Ahri'].map((id) => ({ id, score: 1, measured: null, reasons: [] }));
  const live = (...enemies: object[]) => fixture<DraftModel>({ ...model, live: true, enemies });
  const pointing = live({ cellId: 7, championId: 'Zed', role: 'MIDDLE', hovering: true });
  const screen = fixture<DraftScreen>({ model: live({ cellId: 7, championId: null, role: null }), all: points });

  for (const old of [false, true]) {
    const drawn = drawnOver(pointing, screen, old);
    assert.deepStrictEqual([drawn.model.enemies, drawn.all.map((pick) => pick.id)], [pointing.enemies, ['Lux', 'Ahri']], `old: ${old}`);
  }
});

test('rule 1: the details window opens with the draft and without a kit, and has the kit once it is worked out', async () => {
  const { engine, source } = fakeEngine();
  const runes = deferred<void>();
  source.focus.mockImplementation(async (_request, items) => {
    if (items !== 'quick') await runes.promise;
    return answered({ kit: kit(items === 'quick' ? 'usual' : 'chosen'), items: { progress: items === 'quick' ? 'quick' : 'whole', failed: false }, pick: 'here' });
  });
  const question = () => draftQuestion(engine, data, { ...asked, championId: 'Ahri' });
  await prepare(engine, question());

  const registry = new ServiceRegistry();
  registry.add(EngineService, engine);
  const window = await renderHook(() => useEngine(question()), registry);
  const first = window.renders[0].value!;
  assert.deepStrictEqual([first.focus, first.pick, first.kit], ['Ahri', 'here', null]);

  await act(async () => { runes.resolve(); });
  assert.deepStrictEqual(window.current.value?.kit, kit('chosen'));
});
