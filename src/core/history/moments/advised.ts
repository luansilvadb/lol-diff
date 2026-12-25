// The engine's answer and its learning history, cut down to what a moment keeps.
import type { MatchAnswer } from '../../recommendation/generatedTypes.ts';
import type { LearningEntry } from '../types.ts';
import type { Advised, LearnedGame } from './types.ts';

export function advisedOf(answer: MatchAnswer, buildGold: number): Omit<Advised, 'context'> {
  const { main, others, state } = answer.advice;
  const next = answer.build.next;
  return {
    buildGold,
    role: answer.role,
    opponent: answer.opponent,
    order: answer.fullIds,
    boots: answer.build.boots,
    starting: answer.starting,
    now: {
      state,
      main: main && { id: main.id, cost: main.cost, missing: main.missing, buy: main.buy?.id ?? null },
      others: others.map((o) => o.id),
    },
    next: next ? { id: next.id, cost: next.cost, buy: next.buy?.id ?? null } : null,
  };
}

// Two answers that tell the player the same thing: build order, boots and what to buy now. Gold
// still missing moves every poll and is left out.
export const adviceKey = ({ role, opponent, order, boots, starting, now, next }: Omit<Advised, 'context'>): string =>
  JSON.stringify([role, opponent, order, boots?.id, boots?.upgrade, starting, now.state, now.main?.id, now.main?.buy, next?.id, next?.buy]);

export function learnedOf(history: LearningEntry[], championId: string | null): LearnedGame[] {
  return history.filter((g) => g.championId === championId).map((g) => ({
    opponentId: g.opponentId, enemies: (g.enemies ?? []).map((e) => e.championId), items: g.items, win: g.win,
  }));
}
