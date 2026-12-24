// Temporary. Random pieces of requests drawn from a database, with a share of the odd values a
// League client could send: unknown ids, nulls, levels out of range.
import type { Db, Role } from '../../src/core/data/types.ts';
import { ROLES } from '../../src/core/data/types.ts';
import type { Random } from './random.ts';

const ODD_ITEMS = [999999, 0, 1001, 2422, 3005, 3010, 3013, 3117, 3176, 3330, 3340, 3364, 3513, 2003, 5.5, -1, null];

export interface Ctx {
  db: Db;
  rng: Random;
}

export const championIds = (db: Db) => db.champions.map((c) => c.id);

export const championId = ({ db, rng }: Ctx, unknown = 0.02): string =>
  !db.champions.length || rng.chance(unknown) ? 'Nobody' : rng.pick(db.champions).id;

export const team = (ctx: Ctx, size: number): string[] => ctx.rng.sample(championIds(ctx.db), size);

export function itemId({ db, rng }: Ctx, odd = 0.08): number {
  if (!db.items.length || rng.chance(odd)) return rng.pick(ODD_ITEMS) as number;
  const legendary = db.items.filter((i) => i.category === 'legendary');
  return legendary.length && rng.chance(0.5) ? rng.pick(legendary).id : rng.pick(db.items).id;
}

export const itemList = (ctx: Ctx, max: number, odd = 0.08): number[] =>
  ctx.rng.list(ctx.rng.int(max + 1), () => itemId(ctx, odd));

export const role = (rng: Random): Role => rng.pick(ROLES);

export function level(rng: Random): number {
  if (rng.chance(0.08)) return rng.pick([0, 19, 25, -3, 7.5, null as unknown as number]);
  return rng.between(1, 18);
}

export function score(rng: Random) {
  const out: { kills?: number; deaths?: number; assists?: number } = {};
  const value = (max: number) => (rng.chance(0.03) ? (null as unknown as number) : rng.int(max));
  if (rng.chance(0.93)) out.kills = value(25);
  if (rng.chance(0.93)) out.deaths = value(20);
  if (rng.chance(0.93)) out.assists = value(30);
  return out;
}

export function scoreLine(ctx: Ctx, ids: string[]) {
  const picked = ids.filter(() => ctx.rng.chance(0.9));
  return Object.fromEntries(picked.map((id) => [id, ctx.rng.chance(0.02) ? (null as unknown as object) : score(ctx.rng)]));
}

export function itemsByChampion(ctx: Ctx, ids: string[], max = 6, nulls = 0.005) {
  const entry = (id: string): [string, number[]] => [id, ctx.rng.chance(nulls) ? (null as unknown as number[]) : itemList(ctx, max)];
  return Object.fromEntries(ids.filter(() => ctx.rng.chance(0.85)).map(entry));
}

export const levels = (ctx: Ctx, ids: string[]) =>
  Object.fromEntries(ids.filter(() => ctx.rng.chance(0.9)).map((id) => [id, level(ctx.rng)]));
