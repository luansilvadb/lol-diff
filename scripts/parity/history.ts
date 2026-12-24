// Temporary. Match histories: mostly of the champion asked about, with the holes saved histories
// have and, when `extras`, the fields a saved entry carries beyond what the engine reads.
import type { LearningEntry } from '../../src/core/engine/types.ts';
import { championId, itemList, role, team, type Ctx } from './pools.ts';

export interface Story {
  me: string;
  enemies: (string | null)[];
}

function entry(ctx: Ctx, story: Story, index: number, extras: boolean): LearningEntry {
  const { rng } = ctx;
  const known = story.enemies.filter((e): e is string => !!e);
  const enemyId = () => (known.length && rng.chance(0.6) ? rng.pick(known) : rng.chance(0.05) ? null : championId(ctx));
  const enemies = rng.list(rng.int(6), () => {
    const enemy: LearningEntry['enemies'][number] = { championId: enemyId() };
    if (rng.chance(0.4)) enemy.position = rng.chance(0.2) ? null : role(rng);
    if (rng.chance(0.5)) enemy.items = itemList(ctx, 4);
    return enemy;
  });
  const out: Record<string, unknown> = { id: `g${index}`, championId: rng.chance(0.75) ? story.me : championId(ctx) };
  if (rng.chance(0.5)) out.role = rng.chance(0.2) ? null : role(rng);
  if (rng.chance(0.95)) out.opponentId = enemyId();
  out.enemies = enemies;
  if (rng.chance(0.97)) out.items = rng.chance(0.02) ? null : itemList(ctx, 7, 0.05);
  if (rng.chance(0.96)) out.win = rng.chance(0.06) ? null : rng.chance(0.5);
  if (extras) Object.assign(out, { date: 1700000000000 + index, queueId: 420, allies: team(ctx, 2), kda: [1, 2, 3], cs: 180 });
  return out as unknown as LearningEntry;
}

// size: how many games; a few histories are broken in the ways the engine refuses.
export function history(ctx: Ctx, story: Story, size: number, extras = false): LearningEntry[] {
  const games = ctx.rng.list(size, () => 0).map((_, i) => entry(ctx, story, i, extras));
  if (games.length && ctx.rng.chance(0.004)) games[ctx.rng.int(games.length)] = null as unknown as LearningEntry;
  if (games.length && ctx.rng.chance(0.004)) delete (games[0] as { enemies?: unknown }).enemies;
  return games;
}

// Empty, small or (rarely) large.
export function historySize(ctx: Ctx): number {
  const { rng } = ctx;
  if (rng.chance(0.3)) return 0;
  if (rng.chance(0.01)) return rng.between(150, 300);
  return rng.chance(0.85) ? rng.between(1, 8) : rng.between(20, 50);
}
