// What the champion select screen asks the engine, and the details window opened while the
// client's rune pages are still being read.
import { test, vi } from 'vitest';
import assert from 'node:assert';
import { act } from 'react';
import { Answers } from '../../../src/features/builds/Answers.ts';
import { useEngine } from '../../../src/features/builds/hooks/useEngine.ts';
import { EngineService, prepare, StaleBase } from '../../../src/features/builds/index.ts';
import { draftQuestion, type Asked, type DraftScreen } from '../../../src/features/champSelect/draftScreen.ts';
import type { DraftModel } from '../../../src/features/champSelect/types.ts';
import type { GameData } from '../../../src/features/database/index.ts';
import { ServiceRegistry } from '../../../src/shared/hooks/services.tsx';
import { fixture } from '../../helpers.ts';
import { deferred, renderHook } from '../../renderHook.ts';
import { answered, CLIENT_PAGE, fakeEngine, WANTED, WHOLE } from '../builds/fakeEngine.ts';

const data = fixture<GameData>({ champ: (id: string | null) => (id ? { key: 103, id } : null) });
const model = fixture<DraftModel>({
  live: false, allies: [{ cellId: 2, championId: 'Ahri', role: 'MIDDLE', isMe: true }], enemies: [], bans: [], myRole: 'MIDDLE',
});
const asked: Asked = { source: 'manual', model, marked: null, preview: null };
const kit = (name: string) => ({ build: { championId: 'Ahri', order: [], name } });
const last = (focus: string) => fixture<DraftScreen>({ focus, kit: kit('on screen') });

function asking(focus: (partial: (answer: unknown) => void) => unknown) {
  let depends = 'before';
  const engine = fixture<EngineService>({
    depends: () => depends,
    draftBoard: async () => ({ opponent: 'Zed', all: [] }),
    draftFocus: async (_input: unknown, _focus: unknown, _mine: unknown, _by: unknown, partial: (answer: unknown) => void) => focus(partial),
  });
  return { engine, question: draftQuestion(engine, data, asked), change: () => { depends = 'after'; } };
}

test('while the client\'s pages are read the kit of the same champion stays, and another\'s does not', async () => {
  const { question } = asking((partial) => { partial({ kit: null, items: { progress: 'quick' } }); return { kit: kit('new'), items: WHOLE }; });
  const published: DraftScreen[] = [];
  const screen = await question.ask((part) => published.push(part), last('Ahri'));
  await question.ask((part) => published.push(part), last('Lux'));

  assert.deepStrictEqual(published.map((part) => part.kit), [kit('on screen'), null]);
  assert.deepStrictEqual([screen.kit, screen.focus, screen.mine, screen.opponent, screen.model], [kit('new'), 'Ahri', 'Ahri', 'Zed', model]);
});

test('a kit that could not be worked out leaves the one on screen', async () => {
  vi.spyOn(console, 'error').mockImplementation(() => {});
  const { question } = asking(() => ({ kit: null, kitError: 'no build' }));

  assert.deepStrictEqual((await question.ask(() => {}, last('Ahri'))).kit, kit('on screen'));
  vi.restoreAllMocks();
});

test('an answer after a failed read of the client stays marked, so that it is not kept', async () => {
  vi.spyOn(console, 'error').mockImplementation(() => {});
  const { engine, client, wantPages } = fakeEngine();
  client.connected = true;
  wantPages('focus');
  client.lcu.get.mockRejectedValue(new Error('404'));
  const question = draftQuestion(engine, data, { ...asked, championId: 'Ahri' });
  const answers = new Answers();
  const screen = await question.ask(() => {}, undefined);
  answers.keep(question.key, screen);

  assert.deepStrictEqual([screen.pagesUnread, answers.peek(question.key)], [true, undefined]);
  vi.restoreAllMocks();
});

test('a board and a focus worked out over different data are dropped', async () => {
  const { question, change } = asking(() => { change(); return { kit: null }; });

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

test('a slow client does not hold the details window back: it opens with the build\'s own runes, then has the client\'s', async () => {
  const { engine, source, client } = fakeEngine();
  client.connected = true;
  const pages = deferred<unknown>();
  client.lcu.get.mockReturnValue(pages.promise);
  source.focus.mockImplementation(async (request) => {
    const read = !!(request as { pages: { MIDDLE?: unknown } }).pages?.MIDDLE;
    return answered({ kit: read ? kit('client page') : kit('own'), items: WHOLE, wantedPages: read ? null : WANTED, notes: 'here' });
  });
  const question = () => draftQuestion(engine, data, { ...asked, championId: 'Ahri' });
  // Resolves with the client still silent, well within the safety net.
  await prepare(engine, question());

  const registry = new ServiceRegistry();
  registry.add(EngineService, engine);
  const window = await renderHook(() => useEngine(question()), registry);
  const first = window.renders[0].value as DraftScreen & { notes: string };
  assert.deepStrictEqual([first.focus, first.notes, first.kit], ['Ahri', 'here', kit('own')]);

  await act(async () => { pages.resolve([CLIENT_PAGE]); });
  assert.deepStrictEqual(window.current.value?.kit, kit('client page'));
  assert.strictEqual(client.lcu.get.mock.calls.length, 1);
});
