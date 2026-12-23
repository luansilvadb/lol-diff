// The scoreboard's words: what the enemy team hits with, and the objectives each team took.
import type { Objectives } from '../../core/live/types.ts';
import type { TextKey } from '../../core/shared/json.ts';

export type ThreatWord = 'assassins' | 'tanks' | 'healing' | 'cc' | 'ranged';

export interface DamageProfile {
  kind: 'physical' | 'magic' | 'mixed';
  ad: number;
  ap: number;
  also: ThreatWord[];
}

const WORDS: [string, ThreatWord][] = [['threat.burst', 'assassins'], ['threat.tanks', 'tanks'], ['threat.healing', 'healing'], ['threat.cc', 'cc'], ['threat.autoAttack', 'ranged']];
// From this share on, one kind of damage is what the team does.
const MOSTLY = 60;

export function damageProfile(threats: TextKey[]): DamageProfile | null {
  const split = threats.find((x) => x.key === 'threat.damageSplit');
  if (!split) return null;
  const ad = Number(split.params?.ad ?? 0);
  const ap = Number(split.params?.ap ?? 0);
  const kind = ad >= MOSTLY ? 'physical' : ap >= MOSTLY ? 'magic' : 'mixed';
  return { kind, ad, ap, also: WORDS.filter(([key]) => threats.some((x) => x.key === key)).map(([, word]) => word) };
}

export type ObjectiveKey = 'dragons' | 'grubs' | 'heralds' | 'barons' | 'atakhan' | 'towers' | 'inhibs';
const ORDER: ObjectiveKey[] = ['dragons', 'grubs', 'heralds', 'barons', 'atakhan', 'towers', 'inhibs'];

export const objectiveCounts = (o: Objectives): { key: ObjectiveKey; n: number }[] =>
  ORDER.map((key) => ({ key, n: key === 'dragons' ? o.dragons.length : o[key] })).filter((x) => x.n > 0);

// The champion's name is set large; longer names step down so the scoreboard keeps its place.
export const titleSize = (name: string): '' | 'long' | 'xlong' => (name.length > 11 ? 'xlong' : name.length > 7 ? 'long' : '');

// From the size a long name falls back to (`floor`, at which it is `width` wide) up to `max`,
// as far as the room beside the score allows. Never below the floor.
export const fittedSize = (floor: number, max: number, width: number, room: number) =>
  (width > 0 ? Math.max(floor, Math.min(max, Math.floor((floor * room) / width))) : floor);
