// What an enemy's items give.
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
