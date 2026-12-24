// Reading the database files of a folder, as the engine check of the robot and the tests do. The
// app gets the same files from Rust in one answer (platform/database).
import type { Db, DbMeta, RawDatabase } from './types.ts';

// Reads one file of a database folder as text (null when missing).
export type DataReader = (file: string) => Promise<string | null>;

const parse = <T>(text: string | null, fallback: T): T => {
  try { return text === null ? fallback : JSON.parse(text); } catch { return fallback; }
};

export function indexDatabase(raw: RawDatabase): Db {
  const db: Db = { ...raw, byId: {}, byKey: {}, itemById: {} };
  for (const c of db.champions) { db.byId[c.id] = c; db.byKey[c.key] = c; }
  for (const i of db.items) db.itemById[i.id] = i;
  return db;
}

export async function readRawDatabase(read: DataReader): Promise<RawDatabase> {
  const file = async <T>(name: string, fallback: T) => parse<T>(await read(name).catch((): null => null), fallback);
  const [meta, champions, items, runes, summoners] = await Promise.all([
    file<DbMeta | null>('meta.json', null),
    file('champions.json', []),
    file('items.json', []),
    file('runes.json', { trees: [], shards: [] }),
    file('summoners.json', []),
  ]);
  return { meta, champions, items, runes, summoners };
}

export async function loadDatabase(read: DataReader): Promise<Db> {
  return indexDatabase(await readRawDatabase(read));
}
