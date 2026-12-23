// What each legendary item is worth to a champion on its own in one request: stats, effects,
// proven core and the player's history. The situational value is kept apart, because how much
// it counts depends on the moment the build is picked for (recommendBuild.ts).
import type { Champion, Db, Item } from '../../data/types.ts';
import type { TextKey } from '../../shared/json.ts';
import { itemLessons } from '../history/learning.ts';
import type { BuildRequest, ItemStyle, Threats } from '../types.ts';
import { effectScore } from './itemEffects.ts';
import { baseScore, coreBonus, situational, WEIGHTS, type SituationalReason } from './itemScoring.ts';

export interface Scored {
  item: Item;
  base: number;
  top: string[];
  sit: SituationalReason[];
  learned: TextKey[];
  sitScore: number;
}

export function scoreItems(db: Db, champ: Champion, cls: ItemStyle, t: Threats, req: BuildRequest): Scored[] {
  const lessons = itemLessons(req.history || null, { championId: req.championId, enemyId: req.enemyId || null, enemyIds: req.enemyIds || [] });
  return db.items.filter((i) => i.category === 'legendary').map((item) => {
    const base = baseScore(item, WEIGHTS[cls], champ);
    const sit = situational(item, cls, t);
    const lesson = lessons[item.id];
    // The player's own results with this champion in similar matches nudge item values.
    const learned = lesson && Math.abs(lesson.bonus) >= 0.1
      ? [{ key: lesson.bonus > 0 ? 'build.historyWin' : 'build.historyLoss', params: { wins: lesson.wins, games: lesson.games } }] : [];
    // Heal and shield power and mana regeneration mark an enchanter's item: its effects serve allies.
    const forAllies = cls !== 'enchanter' && (item.features.stats.hsp || item.features.stats.manaRegen) ? 1.5 : 0;
    // Crit chance is paid for and unused by a style that does not build crit.
    const wasted = (WEIGHTS[cls].crit || 0) < 0.5 && 'crit' in item.features.stats ? 1 : 0;
    const own = base.score + effectScore(item, cls).score + coreBonus(item, cls) + (lesson ? lesson.bonus : 0) - forAllies - wasted;
    return { item, base: own, top: base.top, sit, learned, sitScore: sit.reduce((s, r) => s + r.v, 0) };
  });
}
