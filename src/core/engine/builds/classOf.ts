// The build class of a champion in a role: decides stat weights, starters, boots and runes.
import type { Champion } from '../../data/types.ts';
import { hasArchetype as has } from '../archetypes.ts';
import { knownClass } from '../knowledge/champions.ts';
import type { BuildClass } from '../types.ts';

const SOLO_LANES = ['TOP', 'MIDDLE', 'BOTTOM'];

// A support mage played in a solo lane (Neeko or Zyra top/mid, Seraphine bot, Karma mid) builds
// damage like a mage, not the support's utility or tank items.
const isLaneMage = (c: Champion, role: string | null) =>
  c.damageType === 'AP' && has(c, ['MAGE']) && !!role && SOLO_LANES.includes(role);

// Fighters tagged TANK (Xin Zhao, Warwick, Garen, Sett…) are bruisers; only pure tanks count here.
const isPureTank = (c: Champion) => has(c, ['VANGUARD', 'WARDEN'])
  || (has(c, ['TANK']) && c.ratings.damage <= 2 && !has(c, ['FIGHTER', 'DIVER', 'JUGGERNAUT', 'SKIRMISHER']));

function apClass(c: Champion): BuildClass {
  if (has(c, ['FIGHTER', 'JUGGERNAUT', 'DIVER', 'SKIRMISHER']) && c.attackType === 'MELEE') return 'ap-bruiser';
  if (has(c, ['BATTLEMAGE'])) return 'mage-battle';
  if (has(c, ['ARTILLERY'])) return 'mage-artillery';
  return 'mage-burst';
}

function adClass(c: Champion): BuildClass {
  if (has(c, ['ASSASSIN']) && (c.ratings.toughness <= 1 || !has(c, ['FIGHTER', 'DIVER', 'JUGGERNAUT']))) return 'assassin-ad';
  if (has(c, ['MARKSMAN'])) return 'marksman';
  return 'bruiser';
}

export function classOf(c: Champion, role: string | null): BuildClass {
  const known = knownClass(c.id, role);
  if (known) return known;
  const ap = c.damageType === 'AP';
  const laneMage = isLaneMage(c, role);
  if (has(c, ['MARKSMAN']) && !ap) return 'marksman';
  if (has(c, ['ENCHANTER']) && !laneMage) return 'enchanter';
  if (isPureTank(c)) return role === 'SUPPORT' ? 'support-tank' : 'tank';
  if (has(c, ['CATCHER']) && !laneMage) return ap ? 'support-tank' : 'assassin-ad';
  return ap ? apClass(c) : adClass(c);
}
