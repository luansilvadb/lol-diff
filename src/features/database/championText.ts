// The sentences of the champion page built from the database: who the champion is, what each
// ability costs and reaches.

type Translate = (key: string, params?: Record<string, string | number>) => string;

// "A", "A and B", "A, B and C".
export function joinList(parts: string[], and: string): string {
  return parts.length < 2 ? parts.join('') : `${parts.slice(0, -1).join(', ')}${and}${parts[parts.length - 1]}`;
}

interface Kit { positions: string[]; tags: string[]; damageType: string; attackType: string }

// "Mid. Mage and assassin, ranged magic damage."
export function kitLine(c: Kit, t: Translate): string {
  const and = t('champion.and');
  const roles = joinList(c.positions.map((p) => t(`role.${p}`)), and);
  const classes = joinList(c.tags.map((tag, i) => (i ? t(`tag.${tag}`).toLowerCase() : t(`tag.${tag}`))), and);
  const kit = t('champion.kitLine', { classes, damage: t(`champion.damage.${c.damageType}`), reach: t(`champion.reach.${c.attackType}`) });
  return roles ? `${roles}. ${kit}` : kit;
}

// The first and last rank of "12/11/10/9/8" (equal when the value never changes); null when
// there is nothing to say.
export function rankRange(text: string | undefined): { from: string; to: string } | null {
  const ranks = (text || '').split('/').map((x) => x.trim()).filter(Boolean);
  if (!ranks.length || ranks.every((x) => Number(x) === 0)) return null;
  return { from: ranks[0], to: ranks[ranks.length - 1] };
}

// Data Dragon writes abilities that work across the map as 25000.
const GLOBAL_RANGE = 25000;

export function abilityMeta(a: { cooldown?: string; cost?: string; range?: string }, t: Translate, locale: string): string {
  const num = (x: string) => Number(x).toLocaleString(locale);
  const part = (key: string, text: string | undefined) => {
    const r = rankRange(text);
    if (!r) return null;
    return r.from === r.to ? t(`champion.${key}`, { n: num(r.from) }) : t(`champion.${key}Range`, { from: num(r.from), to: num(r.to) });
  };
  const range = Number(a.range) >= GLOBAL_RANGE ? undefined : a.range;
  return [part('cooldown', a.cooldown), part('cost', a.cost), part('range', range)].filter(Boolean).join(', ');
}

// "8 games, 75% wins", or that there are none.
export function recordLine(games: number, wins: number, t: Translate): string {
  if (!games) return t('champions.noRecord');
  return t(games === 1 ? 'champions.recordOne' : 'champions.record', { n: games, rate: Math.round((wins / games) * 100) });
}
