// The sentences of the champion page built from the database: who the champion is, what each
// ability costs and reaches.

type Translate = (key: string, params?: Record<string, string | number>) => string;

// "A", "A and B", "A, B and C".
export function joinList(parts: string[], and: string): string {
  return parts.length < 2 ? parts.join('') : `${parts.slice(0, -1).join(', ')}${and}${parts[parts.length - 1]}`;
}

interface Kit { positions: string[]; tags: string[]; damageType: string; attackType: string }

// "Mid. Mage and assassin, ranged magic damage." A role named as the class after it is not said
// twice ("Support and tank, ...").
export function kitLine(c: Kit, t: Translate): string {
  const and = t('champion.and');
  const roles = joinList(c.positions.map((p) => t(`role.${p}`)), and);
  const names = c.tags.map((tag, i) => (i ? t(`tag.${tag}`).toLowerCase() : t(`tag.${tag}`)));
  const classes = joinList(names, and);
  const kit = t('champion.kitLine', { classes, damage: t(`champion.damage.${c.damageType}`), reach: t(`champion.reach.${c.attackType}`) });
  return roles && roles !== names[0] ? `${roles}. ${kit}` : kit;
}

// The values of "12/11/10/9/8" by rank; none when there is nothing to say (always zero).
function ranksOf(text: string | undefined): string[] {
  const ranks = (text || '').split('/').map((x) => x.trim()).filter(Boolean);
  return ranks.every((x) => Number(x) === 0) ? [] : ranks;
}

// Whether the first and last values tell the others: the same step from each rank to the next.
export function isEvenProgression(ranks: string[]): boolean {
  const steps = ranks.slice(1).map((x, i) => Number(x) - Number(ranks[i]));
  return steps.every((step) => Math.abs(step - steps[0]) < 1e-6);
}

// The game files write abilities that work across the map as 25000, and those that only touch
// their caster with a small number (1, 20) that is no distance: a melee attack reaches 125.
const GLOBAL_RANGE = 25000;
const REACH = 100;

interface AbilityNumbers { cooldown?: string; cost?: string; range?: string }

// The figures an ability has to show: not the ones always zero, nor a range that is no distance.
function figuresOf(a: AbilityNumbers) {
  const range = ranksOf(a.range);
  const none = range.every((x) => Number(x) >= GLOBAL_RANGE) || range.every((x) => Number(x) < REACH);
  return ([['cooldown', ranksOf(a.cooldown)], ['cost', ranksOf(a.cost)], ['range', none ? [] : range]] as const)
    .filter(([, ranks]) => ranks.length);
}

export function abilityMeta(a: AbilityNumbers, t: Translate, locale: string): string {
  const num = (x: string) => Number(x).toLocaleString(locale);
  return figuresOf(a).map(([key, ranks]) => {
    // An uneven list would be misread from its ends ("3,000" for 3000/4500/6000/3000/3000).
    if (!isEvenProgression(ranks)) return t(`champion.${key}`, { n: ranks.map(num).join('/') });
    const [from, to] = [num(ranks[0]), num(ranks[ranks.length - 1])];
    return from === to ? t(`champion.${key}`, { n: from }) : t(`champion.${key}Range`, { from, to });
  }).join(', ');
}

// Every rank of each figure, one line each: what the tooltip shows.
export function abilityRanks(a: AbilityNumbers, t: Translate, locale: string): string[] {
  return figuresOf(a).map(([key, ranks]) => t(`champion.${key}Ranks`, { n: ranks.map((x) => Number(x).toLocaleString(locale)).join(' / ') }));
}

// "8 games, 75% wins", or that there are none.
export function recordLine(games: number, wins: number, t: Translate): string {
  if (!games) return t('champions.noRecord');
  return t(games === 1 ? 'champions.recordOne' : 'champions.record', { n: games, rate: Math.round((wins / games) * 100) });
}
