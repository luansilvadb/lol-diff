// Stat weights per item style: how much each point of a stat matters to it (0 or absent: none).
import type { ItemStyle } from '../types.ts';

export const WEIGHTS: Record<ItemStyle, Record<string, number>> = {
  marksman: { ad: 1, as: 1, crit: 1.2, lifesteal: 0.5, armorPen: 0.7, msPct: 0.3 },
  'mage-burst': { ap: 1.1, magicPen: 0.5, magicPenFlat: 1, haste: 0.8, mana: 0.6 },
  'mage-battle': { ap: 1, hp: 0.7, haste: 0.7, magicPen: 0.6, mana: 0.3, omnivamp: 0.3 },
  'mage-artillery': { ap: 1.1, haste: 1, mana: 0.7, magicPen: 0.5, magicPenFlat: 0.8 },
  'assassin-ad': { ad: 1.1, lethality: 1.2, haste: 0.8, msPct: 0.4, armorPen: 0.5 },
  bruiser: { ad: 1, hp: 0.9, haste: 0.8, armor: 0.35, mr: 0.3, omnivamp: 0.4, lifesteal: 0.2, as: 0.2, armorPen: 0.4 },
  'ap-bruiser': { ap: 1, hp: 0.8, haste: 0.6, armor: 0.3, mr: 0.3, omnivamp: 0.5, magicPen: 0.4, as: 0.2 },
  tank: { hp: 1, armor: 1, mr: 1, haste: 0.6 },
  enchanter: { hsp: 1.2, haste: 1, ap: 0.5, manaRegen: 1, mana: 0.3, hp: 0.2 },
  'support-tank': { hp: 0.9, armor: 0.8, mr: 0.8, haste: 0.8 },
  onhit: { ad: 0.9, as: 1.1, lifesteal: 0.5, hp: 0.3, crit: 0.3, armorPen: 0.3, haste: 0.2 },
  'crit-fighter': { ad: 1, as: 0.8, crit: 1.2, lifesteal: 0.5, armorPen: 0.5, hp: 0.25 },
  'ap-attacker': { ap: 1, as: 0.9, haste: 0.4, magicPen: 0.5, magicPenFlat: 0.7, ad: 0.2 },
  'caster-ad': { ad: 1.1, haste: 1, mana: 0.5, armorPen: 0.6, lethality: 0.4, hp: 0.3 },
};
