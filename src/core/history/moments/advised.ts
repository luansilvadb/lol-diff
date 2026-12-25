// The engine's answer, cut down to what a moment keeps.
import type { MatchAnswer } from '../../recommendation/generatedTypes.ts';
import type { Advised } from './types.ts';

export function advisedOf(answer: MatchAnswer, buildGold: number): Omit<Advised, 'context'> {
  const { main, others, state } = answer.advice;
  const { next, boots } = answer.build;
  const { question } = answer.items;
  return {
    buildGold,
    role: answer.role,
    opponent: answer.opponent,
    order: answer.fullIds,
    boots: boots && { id: boots.id, upgrade: boots.upgrade },
    starting: answer.starting,
    now: {
      state,
      main: main && { id: main.id, cost: main.cost, missing: main.missing, buy: main.buy?.id ?? null },
      others: others.map((o) => o.id),
    },
    next: next ? { id: next.id, cost: next.cost, buy: next.buy?.id ?? null } : null,
    ...(question && { question }),
  };
}

// Two answers that tell the player the same thing. Gold still missing moves every poll and is left
// out, and so is the question, which is not shown.
export const adviceKey = ({ role, opponent, order, boots, starting, now, next }: Omit<Advised, 'context'>): string =>
  JSON.stringify([role, opponent, order, boots, starting, now.state, now.main && [now.main.id, now.main.cost, now.main.buy], now.others, next]);
