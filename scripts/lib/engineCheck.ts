// Runs the real recommendation engine over a database, so the data robot does not publish one
// that breaks it or turns the builds upside down. It goes away when the engine is ported to Rust.
import fs from 'node:fs';
import path from 'node:path';
import { loadDatabase } from '../../src/core/data/store.ts';
import { ROLES, type Db, type Role } from '../../src/core/data/types.ts';
import { recommendBuild } from '../../src/core/engine/builds/recommendBuild.ts';
import { suggestCounters } from '../../src/core/engine/counters/suggestCounters.ts';
import type { Build } from '../../src/core/engine/types.ts';

// No enemy, then one of each kind of lane threat.
const ENEMIES = [null, 'Darius', 'Ahri', 'Jinx', 'Leona'];

export interface Failure { champion: string | null; role: string | null; enemy: string | null; reason: string }

export interface EngineCheck {
  total: number;
  failures: Failure[];
  compared: number;
  samePercent: number | null;
  changed: string[];
}

export const readDatabase = (dir: string): Promise<Db> => loadDatabase(async (file) => {
  try { return fs.readFileSync(path.join(dir, file), 'utf8'); } catch { return null; }
});

const build = (db: Db, championId: string, role: Role | undefined, enemyId: string | null) =>
  recommendBuild(db, { championId, role, enemyId, enemyIds: enemyId ? [enemyId] : [] });

// The three core items, in any order.
const mainBuild = (b: Build) => b.core.map((item) => item.id).sort((x, y) => x - y).join();

function problemOf(db: Db, b: Build): string | null {
  if (!b.core.length || !b.full.length) return 'empty build';
  const boots = b.boots ? [b.boots.id, ...(b.boots.upgrade ? [b.boots.upgrade] : [])] : [];
  const ids = [...b.starters, ...b.core, ...b.situational].map((item) => item.id);
  const missing = [...ids, ...boots, ...b.full, ...b.order].find((id) => !db.itemById[id]);
  return missing === undefined ? null : `item ${missing} is not in the database`;
}

// The main build of the published database, when it can be compared: same champion and role.
function published(db: Db | null, championId: string, role: Role | undefined, enemyId: string | null) {
  const champion = db?.byId[championId];
  if (!db || !champion || (role ? !champion.positions.includes(role) : champion.positions.length)) return null;
  try { return mainBuild(build(db, championId, role, enemyId && db.byId[enemyId] ? enemyId : null)); } catch { return null; }
}

// Champion and position of the published database that this one no longer has: their builds are
// gone, which is a change. Left out, losing positions would raise the share that stayed the same.
function lostPairs(db: Db, before: Db | null) {
  return (before?.champions ?? []).flatMap((champion) => champion.positions
    .filter((role) => !db.byId[champion.id]?.positions.includes(role))
    .map(() => champion.id));
}

export function checkEngine(db: Db, before: Db | null): EngineCheck {
  const failures: Failure[] = [];
  const changed = new Set<string>();
  let total = 0;
  let compared = 0;
  let same = 0;
  const enemies = ENEMIES.filter((id) => !id || db.byId[id]);
  // Runs one computation; an exception or a described problem is a failure of the database.
  const attempt = (champion: string | null, role: string | null, enemy: string | null, task: () => string | null) => {
    total++;
    let reason: string | null;
    try { reason = task(); } catch (e) { reason = (e as Error).message; }
    if (reason) failures.push({ champion, role, enemy, reason });
  };

  for (const champion of db.champions) {
    // A champion without a position still has to get a build.
    for (const role of champion.positions.length ? champion.positions : [undefined]) {
      for (const enemy of enemies) {
        attempt(champion.id, role ?? null, enemy, () => {
          const now = build(db, champion.id, role, enemy);
          const was = published(before, champion.id, role, enemy);
          if (was !== null) {
            compared++;
            if (was === mainBuild(now)) same++;
            else changed.add(champion.id);
          }
          return problemOf(db, now);
        });
      }
    }
  }
  for (const championId of lostPairs(db, before)) {
    compared += enemies.length;
    changed.add(championId);
  }
  for (const role of ROLES) {
    for (const enemyId of enemies) {
      attempt(null, role, enemyId, () => {
        const picks = suggestCounters(db, { role, enemyId });
        if (picks.some((pick) => !db.byId[pick.id])) return 'counter list names an unknown champion';
        const candidates = db.champions.some((c) => c.id !== enemyId && c.positions.includes(role));
        return candidates && !picks.length ? 'empty counter list' : null;
      });
    }
  }
  if (!db.champions.length) failures.push({ champion: null, role: null, enemy: null, reason: 'no champions' });
  const samePercent = compared ? Math.round((1000 * same) / compared) / 10 : null;
  return { total, failures, compared, samePercent, changed: [...changed].sort() };
}
