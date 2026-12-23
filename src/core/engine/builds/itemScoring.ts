// How much an item is worth to an item style (a build class or a narrower style): gold value of its stats under the class
// weights (weights.ts) and a bonus for proven core items, plus its buy order and what it cannot be bought with.
// Its situational value against the enemy threats is in situational.ts.
import type { Champion, Item } from '../../data/types.ts';
import type { ItemStyle } from '../types.ts';

export { situational, type SituationalReason } from './situational.ts';
export { WEIGHTS } from './weights.ts';

const GOLD: Record<string, number> = { ad: 35, ap: 20, armor: 20, mr: 18, hp: 2.67, as: 25, crit: 40, haste: 26.7, lethality: 30, armorPen: 40,
  magicPen: 46, magicPenFlat: 31, lifesteal: 37.5, omnivamp: 40, mana: 1.4, manaRegen: 3, hpRegen: 3, hsp: 66, tenacity: 10, msPct: 39 };

// Proven core items per class, best first. Stat value alone misses what passives give
// (Trinity Force's Spellblade, Sterak's Gage's lifeline), so these get a bonus.
const CLASS_CORE: Partial<Record<ItemStyle, string[]>> = {
  bruiser: ['Trinity Force', 'Sundered Sky', 'Black Cleaver', "Sterak's Gage", "Death's Dance", 'Spear of Shojin', 'Eclipse', 'Hullbreaker', 'Titanic Hydra', 'Ravenous Hydra'],
  marksman: ['Infinity Edge', 'Kraken Slayer', 'Yun Tal Wildarrows', 'The Collector', 'Phantom Dancer', "Lord Dominik's Regards", 'Bloodthirster', "Runaan's Hurricane", 'Statikk Shiv', 'Navori Flickerblade'],
  'assassin-ad': ["Youmuu's Ghostblade", 'Profane Hydra', 'Voltaic Cyclosword', 'Edge of Night', "Serylda's Grudge", 'Axiom Arc', 'Hubris', 'The Collector', 'Eclipse'],
  'mage-burst': ['Stormsurge', 'Shadowflame', 'Malignance', "Rabadon's Deathcap", 'Void Staff', "Zhonya's Hourglass", 'Lich Bane', 'Blackfire Torch'],
  'mage-battle': ["Liandry's Torment", "Rylai's Crystal Scepter", 'Malignance', 'Cosmic Drive', "Rabadon's Deathcap", 'Void Staff', "Zhonya's Hourglass", 'Blackfire Torch'],
  'mage-artillery': ['Malignance', 'Blackfire Torch', 'Shadowflame', "Rabadon's Deathcap", 'Void Staff', "Liandry's Torment"],
  'ap-bruiser': ['Riftmaker', "Liandry's Torment", 'Hextech Rocketbelt', 'Cosmic Drive', "Nashor's Tooth", "Zhonya's Hourglass", "Rabadon's Deathcap"],
  onhit: ['Blade of The Ruined King', "Guinsoo's Rageblade", 'Kraken Slayer', 'Terminus', "Wit's End", 'Immortal Shieldbow', "Death's Dance", 'Experimental Hexplate', "Runaan's Hurricane", 'Phantom Dancer'],
  'crit-fighter': ['Infinity Edge', 'Blade of The Ruined King', 'Immortal Shieldbow', 'Kraken Slayer', "Death's Dance", 'Phantom Dancer', 'The Collector', "Lord Dominik's Regards", 'Bloodthirster', 'Trinity Force'],
  'ap-attacker': ["Nashor's Tooth", "Guinsoo's Rageblade", "Rabadon's Deathcap", 'Shadowflame', "Zhonya's Hourglass", 'Void Staff', 'Lich Bane', 'Terminus'],
  'caster-ad': ['Trinity Force', 'Manamune', 'Spear of Shojin', "Serylda's Grudge", 'Bloodthirster', 'Essence Reaver', 'Black Cleaver'],
  tank: ['Heartsteel', 'Sunfire Aegis', "Jak'Sho, The Protean", 'Hollow Radiance', 'Unending Despair', "Randuin's Omen", 'Kaenic Rookern', 'Force of Nature', "Warmog's Armor", "Dead Man's Plate"],
};

export function coreBonus(item: Item, cls: ItemStyle): number {
  const list = CLASS_CORE[cls];
  const i = list ? list.indexOf(item.nameEn) : -1;
  return i < 0 ? 0 : 1.6 - i * 0.08;
}

// score: stat value in thousands of gold; top: the three stats that give the most.
export function baseScore(item: Item, w: Record<string, number>, champ: Champion): { score: number; top: string[] } {
  let score = 0;
  const contrib: [string, number][] = [];
  for (const [stat, value] of Object.entries(item.features.stats)) {
    const part = (w[stat] || 0) * value * (GOLD[stat] || 0);
    if (part > 0) contrib.push([stat, part]);
    score += part;
  }
  if (champ.resource !== 'MANA' && item.features.stats.mana) score *= 0.35;
  contrib.sort((a, b) => b[1] - a[1]);
  return { score: score / 1000, top: [...new Set(contrib.slice(0, 3).map(([s]) => (s === 'magicPenFlat' ? 'magicPen' : s)))] };
}

// Buy-order rank: % penetration and multiplier items go last.
export function lateItem(item: Item): number {
  const s = item.features.stats;
  if (s.magicPen || s.armorPen >= 30) return 2;
  if (Object.keys(s).length === 1 && (s.ap >= 120 || s.ad >= 60)) return 1;
  return 0;
}

// Two items that share a unique passive (or are both stasis, anti-heal or lifeline) do not stack.
export function conflicts(item: Item, chosen: Item[]): boolean {
  const p = new Set(item.features.passives.filter((x) => x !== 'ACTIVE'));
  return chosen.some((c) => c.features.passives.some((x) => p.has(x))
    || (c.features.flags.grievous && item.features.flags.grievous)
    || (c.features.flags.stasis && item.features.flags.stasis)
    || (c.features.flags.lifeline && item.features.flags.lifeline));
}
