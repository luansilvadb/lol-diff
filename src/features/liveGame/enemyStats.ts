// What an enemy's items give and what that means for the player's build.
import type { PlayingGame } from '../../core/live/types.ts';
import type { TextKey } from '../../core/shared/json.ts';
import type { GameData } from '../database/index.ts';

// The stats worth naming, in the order they are listed.
const STAT_KEYS = ['ad', 'ap', 'lethality', 'armorPen', 'magicPen', 'crit', 'as', 'hp', 'armor', 'mr', 'lifesteal', 'omnivamp', 'hsp'];
const PERCENT = new Set(['armorPen', 'magicPen', 'crit', 'as', 'lifesteal', 'omnivamp', 'hsp']);

export function itemStats(data: GameData, ids: number[]): Record<string, number> {
  const out: Record<string, number> = {};
  for (const id of data.bought(ids)) {
    const stats = data.item(id)?.features.stats || {};
    for (const [k, v] of Object.entries(stats)) out[k] = (out[k] || 0) + v;
  }
  return out;
}

// "115 attack damage, 33 lethality and 250 health"; empty without any of the listed stats.
export function statSummary(t: (key: string, params?: TextKey['params']) => string, stats: Record<string, number>): string {
  const parts = STAT_KEYS.filter((k) => stats[k]).map((k) => t(PERCENT.has(k) ? 'live.statPct' : 'live.statOf', { n: Math.round(stats[k]), stat: t(`stat.${k}`).toLocaleLowerCase() }));
  if (parts.length < 2) return parts[0] ?? '';
  return t('live.and', { a: parts.slice(0, -1).join(', '), b: parts[parts.length - 1] });
}

export function enemyTips(data: GameData, stats: Record<string, number>, game: PlayingGame): string[] {
  const mine = data.champ(game.me.championId);
  const ap = !!mine && mine.damageType === 'AP';
  // A stat none of the items gives is missing from the record.
  const total = (key: string) => stats[key] || 0;
  const tips: string[] = [];
  if (total('armor') >= 60 && !ap) tips.push('enemy.tipArmor');
  if (total('mr') >= 50 && ap) tips.push('enemy.tipMr');
  if (total('lifesteal') + total('omnivamp') >= 8 || stats.hsp) tips.push('enemy.tipHeal');
  if (total('lethality') >= 15) tips.push('enemy.tipLethality');
  if (total('ap') >= 120) tips.push('enemy.tipAp');
  if (total('crit') >= 40) tips.push('enemy.tipCrit');
  if (total('hp') >= 1200) tips.push('enemy.tipHp');
  return tips;
}
