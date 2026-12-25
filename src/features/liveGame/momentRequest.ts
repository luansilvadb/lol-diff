// A saved moment back as what was asked at it, to turn a match into a test: the question of the
// screen, and the one its items were worked out from. The players come back under placeholder
// names: the engine only uses a name to tell the player apart among the allies.
import type { MomentPlayer, MomentsFile } from '../../core/history/moments/types.ts';
import type { PlayingGame } from '../../core/live/types.ts';
import type { ItemQuestion, MatchRequest } from '../../core/recommendation/generatedTypes.ts';
import type { MatchInput } from '../builds/index.ts';
import { matchInput } from './gameModel.ts';

export interface MomentRequest {
  input: MatchInput;
  pages: MatchRequest['pages'];
  // The question behind the recommendation on screen, saved as it was: the `ask` example of the
  // engine takes it from a file. Null when the match was recorded before it was kept.
  question: ItemQuestion | null;
}

// `index`: the moment's place in the file. A moment nobody asked about takes the pages from the
// recommendation before it, and the gold from the latest question.
export function momentRequest({ contexts, moments }: MomentsFile, index: number): MomentRequest {
  const moment = moments[index];
  const upTo = moments.slice(0, index + 1).reverse();
  const advice = upTo.find((m) => m.advice)?.advice;
  const context = advice && contexts[advice.context];
  // The latest question asked by then: the one answered, or a later one that was told the same.
  const asked = upTo.find((m) => m.advice || m.buildGold !== undefined);
  const { slot, runes, ...me } = moment.me;
  const named = (name: string) => (player: MomentPlayer, i: number) => ({ ...player, name: `${name}${i + 1}` });
  const allies = moment.allies.map(named('ally'));
  const page = runes ?? (me.keystone === null ? [] : [me.keystone]);
  const self = { ...me, name: 'me', runes: page.length ? { selectedPerkIds: page } : null };
  const game = {
    gameTime: moment.t, objectives: moment.objectives, me: self,
    allies: [...allies.slice(0, slot), self, ...allies.slice(slot)], enemies: moment.enemies.map(named('enemy')),
  } as unknown as PlayingGame;
  return {
    input: matchInput(game, asked?.advice?.buildGold ?? asked?.buildGold ?? me.gold),
    pages: context?.pages ?? null,
    question: advice?.question ?? null,
  };
}
