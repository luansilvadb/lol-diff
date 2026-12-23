// Champion stats at a level (League's growth formula).
import { fmtFixed } from '../../shared/lib/format.ts';

export const MAX_LEVEL = 18;

// base + growth * (n - 1) * (0.7025 + 0.0175 * (n - 1))
const grow = (base: number, per: number, n: number) => base + per * (n - 1) * (0.7025 + 0.0175 * (n - 1));

// [translation key, value] in the order shown.
export function statRows(s: Record<string, number>, level: number, locale: string): [string, string][] {
  const asGrowth = grow(0, s.attackspeedperlevel, level) / 100;
  const fixed = (v: number, digits: number) => fmtFixed(v, locale, digits);
  return [
    ['stat.hp', fixed(grow(s.hp, s.hpperlevel, level), 0)],
    ['stat.mp', fixed(grow(s.mp, s.mpperlevel, level), 0)],
    ['stat.ad', fixed(grow(s.attackdamage, s.attackdamageperlevel, level), 1)],
    ['stat.as', fixed(s.attackspeed * (1 + asGrowth), 3)],
    ['stat.armor', fixed(grow(s.armor, s.armorperlevel, level), 1)],
    ['stat.mr', fixed(grow(s.spellblock, s.spellblockperlevel, level), 1)],
    ['stat.ms', fixed(s.movespeed, 0)],
    ['stat.range', fixed(s.attackrange, 0)],
    ['stat.hpRegen', fixed(grow(s.hpregen, s.hpregenperlevel, level), 1)],
    ['stat.mpRegen', fixed(grow(s.mpregen, s.mpregenperlevel, level), 1)],
  ];
}
