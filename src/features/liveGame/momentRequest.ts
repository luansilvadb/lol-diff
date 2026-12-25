// A saved moment back as the question the screen asked at it, to turn a match into a test. The
// players come back under placeholder names: the engine only uses a name to tell the player apart
// among the allies.
import type { MomentPlayer, MomentsFile } from '../../core/history/moments/types.ts';
import type { LearningEntry } from '../../core/history/types.ts';
import type { PlayingGame } from '../../core/live/types.ts';
import type { MatchRequest } from '../../core/recommendation/generatedTypes.ts';
import type { MatchInput } from '../builds/index.ts';
import { matchInput } from './gameModel.ts';

export interface MomentRequest {
  input: MatchInput;
  pages: MatchRequest['pages'];
  // What the engine learned from: upload it (engine_history) and ask with the version it returns.
  history: LearningEntry[];
}

// `index`: the moment's place in the file. A moment nobody asked about takes the pages and the
// history from the recommendation before it, and the gold from the latest question.
export function momentRequest({ match, contexts, moments }: MomentsFile, index: number): MomentRequest {
  const moment = moments[index];
  const upTo = moments.slice(0, index + 1).reverse();
  const advice = upTo.find((m) => m.advice)?.advice;
  const context = advice && contexts[advice.context];
  // The latest question asked by then: the one answered, or a later one that was told the same.
  const asked = upTo.find((m) => m.advice || m.buildGold !== undefined);
  const { slot, ...me } = moment.me;
  const named = (name: string) => (player: MomentPlayer, i: number) => ({ ...player, name: `${name}${i + 1}` });
  const allies = moment.allies.map(named('ally'));
  const self = { ...me, name: 'me', runes: me.keystone === null ? null : { selectedPerkIds: [me.keystone] } };
  const game = {
    me: self, allies: [...allies.slice(0, slot), self, ...allies.slice(slot)], enemies: moment.enemies.map(named('enemy')),
  } as unknown as PlayingGame;
  return {
    input: matchInput(game, asked?.advice?.buildGold ?? asked?.buildGold ?? me.gold),
    pages: context?.pages ?? null,
    history: (context?.learned ?? []).map((g, i) => ({
      id: String(i), championId: match.championId ?? '', opponentId: g.opponentId,
      enemies: g.enemies.map((championId) => ({ championId })), items: g.items, win: g.win,
    })),
  };
}
