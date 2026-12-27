// What the champion select screen asks the engine: the board, from which the screen chooses its
// champion in focus, then everything about that champion. The answer carries the draft it was
// worked out for, so the screen is never half of one draft and half of another.
import type { CounterPick, DraftFocus } from '../../core/recommendation/generatedTypes.ts';
import { StaleBase, tuned, type EngineService, type Question, type Tuned } from '../builds/index.ts';
import type { GameData } from '../database/index.ts';
import { draftInput, meanwhile, pointedAt, previewOf } from './draftModel.ts';
import { focusOf } from './focus.ts';
import { steadyOrder } from './steadyOrder.ts';
import type { DraftModel, Source } from './types.ts';

export interface DraftScreen extends Tuned<DraftFocus> {
  source: Source;
  model: DraftModel;
  opponent: string | null;
  all: CounterPick[];
  // The player's own champion, when the database knows it.
  mine: string | null;
  focus: string | null;
}

export interface Asked {
  source: Source;
  model: DraftModel;
  marked: string | null;
  preview: string | null;
  // The champion the details window is about; the screen chooses its own.
  championId?: string;
}

function ownChampion(model: DraftModel, data: GameData): string | null {
  const me = model.allies.find((a) => a.isMe);
  return me && data.champ(me.championId) ? me.championId : null;
}

// The answer over the draft of this moment: pointing at a champion asks nothing, so it shows at once.
// `old`: the answer is still the one about the draft before.
export function drawnOver(now: DraftModel, screen: DraftScreen, old: boolean): DraftScreen {
  const model = old ? meanwhile(screen.model, now) : now;
  const pointed = pointedAt(model);
  return { ...screen, model, all: screen.all.filter(({ id }) => !pointed.has(id)) };
}

// The list of another lane, or of a draft of another kind, is another list.
const listBefore = (last: DraftScreen | undefined, source: Source, { myRole }: DraftModel) =>
  (last?.source === source && last.model.myRole === myRole ? last.all : []);

export function draftQuestion(engine: EngineService, data: GameData, asked: Asked): Question<DraftScreen> {
  const { source, model, marked, championId } = asked;
  const mine = ownChampion(model, data);
  const preview = previewOf(model, asked.preview);
  const depends = engine.depends();
  const input = draftInput(model, marked);
  const keyFor = (about: string | null) => `draft ${depends} ${JSON.stringify([about, source, input, preview])}`;
  return {
    key: keyFor(championId ?? null),
    // The screen's answer is also the one of the details of its focus.
    alsoFor: (screen) => (!championId && screen.focus ? [keyFor(screen.focus)] : []),
    failed: (screen) => screen.items.failed,
    ask: async (publish, last) => {
      const board = await engine.draftBoard(input);
      const all = steadyOrder(board.all, listBefore(last, source, model));
      const focus = championId ?? focusOf(mine, preview, all);
      // Nothing in champion select says why an item is there: it waits for the items only.
      const screen = (answer: DraftFocus): DraftScreen =>
        ({ ...tuned<DraftFocus>(answer, last, 'items'), source, model, opponent: board.opponent, all, mine, focus });
      const answer = await engine.draftFocus(input, focus, championId ? 'details' : 'draft', (partial) => publish(screen(partial)));
      // The board and the focus must have been worked out over the same data.
      if (engine.depends() !== depends) throw new StaleBase();
      if (answer.kitError) console.error('[engine]', answer.kitError);
      return screen(answer);
    },
  };
}
