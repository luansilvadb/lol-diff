// What the champion select screen asks the engine: the board, from which the screen chooses its
// champion in focus, then everything about that champion. The answer carries the draft it was
// worked out for, so the screen is never half of one draft and half of another.
import type { CounterPick, DraftFocus } from '../../core/recommendation/generatedTypes.ts';
import { StaleBase, steady, type EngineService, type Question, type Unread } from '../builds/index.ts';
import type { GameData } from '../database/index.ts';
import { draftInput, previewOf } from './draftModel.ts';
import { focusOf } from './focus.ts';
import { steadyOrder } from './steadyOrder.ts';
import type { DraftModel, Source } from './types.ts';

export interface DraftScreen extends DraftFocus, Unread {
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

// The list of another lane, or of a draft of another kind, is another list.
const listBefore = (last: DraftScreen | undefined, source: Source, { myRole }: DraftModel) =>
  (last?.source === source && last.model.myRole === myRole ? last.all : []);

export function draftQuestion(engine: EngineService, data: GameData, asked: Asked): Question<DraftScreen> {
  const { source, model, marked, championId } = asked;
  const mine = ownChampion(model, data);
  const preview = previewOf(model, asked.preview);
  const depends = engine.depends();
  const keyFor = (about: string | null) => `draft ${depends} ${JSON.stringify([about, source, model, marked, preview])}`;
  return {
    key: keyFor(championId ?? null),
    // The screen's answer is also the one of the details of its focus.
    alsoFor: (screen) => (!championId && screen.focus ? [keyFor(screen.focus)] : []),
    ask: async (publish, last) => {
      const input = draftInput(model, marked);
      const board = await engine.draftBoard(input);
      const all = steadyOrder(board.all, listBefore(last, source, model));
      const focus = championId ?? focusOf(mine, preview, all);
      const screen = (answer: DraftFocus): DraftScreen => ({ ...answer, source, model, opponent: board.opponent, all, mine, focus });
      const kept = last?.focus === focus ? last.kit : null;
      // A partial answer has the items the champion usually buys, or the runes of its own from a
      // client slow with its pages. Without a kit, the one of the same champion stays.
      const answer = await engine.draftFocus(input, focus, mine, championId ? 'details' : 'draft',
        (partial) => publish(screen(steady({ ...partial, kit: partial.kit ?? kept }, kept))));
      // The board and the focus must have been worked out over the same data.
      if (engine.depends() !== depends) throw new StaleBase();
      if (!answer.kitError) return screen(answer);
      console.error('[engine]', answer.kitError);
      return screen({ ...answer, kit: kept });
    },
  };
}
