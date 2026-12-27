// The champion and item database. The types of its files come from the gamedata crate, which writes
// them (generatedTypes.ts); here is only what the app has of its own.
import type { Champion, DbMeta, DbTexts, Item, ProgressFile, RawDatabase, Role, RuneData, SummonerSpell } from './generatedTypes.ts';

export * from './generatedTypes.ts';

export const ROLES: Role[] = ['TOP', 'JUNGLE', 'MIDDLE', 'BOTTOM', 'SUPPORT'];

// How strong each champion is by simulated fights alone (force.json, written by `coach force`).
// Every figure is fights won more in 100 than the usual pick of the lane, with its 95% margin.
export interface ChampionForce {
  mean: number;
  margin: number;
  // [value, margin] at each of the minutes of the file.
  moments: [number, number][];
  // Of the opponents faced, how many it does better against than the usual pick.
  beats: number;
  faced: number;
  fights: number;
}

export interface Force {
  patch: string;
  fights: number;
  minutes: number[];
  // A lane is proven when its list was checked against real matches; the others are not shown.
  lanes: Partial<Record<Lowercase<Role>, { proven: boolean; champions: Record<string, ChampionForce> }>>;
}

// The loaded database with lookup tables (data/store).
export interface Db extends RawDatabase {
  byId: Record<string, Champion>;
  byKey: Record<number, Champion>;
  itemById: Record<number, Item>;
}

// The base on screen in one language, as Rust answers it; a file the base lacks is null.
export interface BaseAnswer {
  release: number;
  revision: number;
  // Its folder, where the icons are.
  dir: string;
  meta: DbMeta | null;
  champions: Champion[] | null;
  items: Item[] | null;
  runes: RuneData | null;
  summoners: SummonerSpell[] | null;
  // Bases made before it, and those whose list proved nothing, go without it.
  force?: Force | null;
  texts: DbTexts | null;
  // How far the engine has come against the builds people make; older bases lack it.
  progress?: ProgressFile | null;
  // The boots past plain Boots: which ones they are is a rule of the engine, in Rust.
  finishedBoots?: number[];
}

// Why the data on screen is not the newest (gamedata-client, status.rs).
export type Outdated =
  | { code: 'download'; patch: string; error: string }
  | { code: 'held'; patch: string }
  | { code: 'stale' };

// Why the last attempt to get the data failed (gamedata-client, situation.rs).
export interface DatabaseProblem { cause: 'offline' | 'server' | 'local'; detail: string }

export interface DatabaseSituation {
  patch: string | null;
  release: number | null;
  outdated: Outdated | null;
  problem: DatabaseProblem | null;
}
