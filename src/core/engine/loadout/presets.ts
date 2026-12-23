// Rune presets per build class, written with English rune names and resolved against the
// current Data Dragon rune trees (runePages.ts), then tuned for the matchup.
import type { Champion } from '../../data/types.ts';
import { hasArchetype } from '../archetypes.ts';
import { knownKeystone } from '../knowledge/champions.ts';
import type { BuildClass, Threats } from '../types.ts';
import { keystonePage } from './keystonePages.ts';

export interface RunePreset {
  tree: string;
  keystone: string;
  rows: string[];
  sub: string;
  subRunes: string[];
  shards: number[];
}

const PRESETS: Record<BuildClass, RunePreset> = {
  marksman: { tree: 'Precision', keystone: 'Lethal Tempo', rows: ['Presence of Mind', 'Legend: Alacrity', 'Coup de Grace'], sub: 'Inspiration', subRunes: ['Magical Footwear', 'Biscuit Delivery'], shards: [5005, 5008, 5011] },
  'mage-burst': { tree: 'Domination', keystone: 'Electrocute', rows: ['Taste of Blood', 'Grisly Mementos', 'Ultimate Hunter'], sub: 'Sorcery', subRunes: ['Manaflow Band', 'Transcendence'], shards: [5008, 5008, 5011] },
  'mage-artillery': { tree: 'Sorcery', keystone: 'Arcane Comet', rows: ['Manaflow Band', 'Transcendence', 'Scorch'], sub: 'Inspiration', subRunes: ['Biscuit Delivery', 'Cosmic Insight'], shards: [5007, 5008, 5011] },
  'mage-battle': { tree: 'Precision', keystone: 'Conqueror', rows: ['Presence of Mind', 'Legend: Haste', 'Last Stand'], sub: 'Sorcery', subRunes: ['Manaflow Band', 'Transcendence'], shards: [5008, 5008, 5011] },
  'assassin-ad': { tree: 'Domination', keystone: 'Electrocute', rows: ['Sudden Impact', 'Grisly Mementos', 'Relentless Hunter'], sub: 'Precision', subRunes: ['Triumph', 'Last Stand'], shards: [5008, 5008, 5011] },
  bruiser: { tree: 'Precision', keystone: 'Conqueror', rows: ['Triumph', 'Legend: Alacrity', 'Last Stand'], sub: 'Resolve', subRunes: ['Bone Plating', 'Unflinching'], shards: [5005, 5008, 5011] },
  'ap-bruiser': { tree: 'Precision', keystone: 'Conqueror', rows: ['Triumph', 'Legend: Haste', 'Last Stand'], sub: 'Resolve', subRunes: ['Bone Plating', 'Unflinching'], shards: [5008, 5008, 5011] },
  tank: { tree: 'Resolve', keystone: 'Grasp of the Undying', rows: ['Demolish', 'Bone Plating', 'Overgrowth'], sub: 'Inspiration', subRunes: ['Magical Footwear', 'Biscuit Delivery'], shards: [5007, 5001, 5011] },
  enchanter: { tree: 'Sorcery', keystone: 'Summon Aery', rows: ['Manaflow Band', 'Transcendence', 'Scorch'], sub: 'Resolve', subRunes: ['Font of Life', 'Revitalize'], shards: [5007, 5008, 5011] },
  'support-tank': { tree: 'Resolve', keystone: 'Aftershock', rows: ['Font of Life', 'Bone Plating', 'Unflinching'], sub: 'Inspiration', subRunes: ['Biscuit Delivery', 'Cosmic Insight'], shards: [5007, 5010, 5011] },
};

// The class preset adjusted for the role only (no matchup), as a fresh copy. A champion with a
// keystone of its own (knowledge/champions.ts) gets the page built around it, with the class shards.
export function rolePreset(cls: BuildClass, role: string | null, champ: Champion | null = null): RunePreset {
  const preset = PRESETS[cls];
  const p = { ...preset, rows: [...preset.rows], subRunes: [...preset.subRunes], shards: [...preset.shards] };
  if (role === 'JUNGLE' && cls === 'tank') Object.assign(p, { keystone: 'Aftershock', rows: ['Font of Life', 'Bone Plating', 'Unflinching'] });
  const own = champ ? knownKeystone(champ.id, role) : null;
  if (champ && own && own !== p.keystone) {
    const ap = champ.damageType === 'AP' || ['mage-burst', 'mage-battle', 'mage-artillery', 'ap-bruiser', 'enchanter'].includes(cls);
    Object.assign(p, keystonePage(own, { cls, ap, melee: champ.attackType === 'MELEE' }));
  }
  return p;
}

const isMeleeDiver = (c: Champion | null) => c?.attackType === 'MELEE' && hasArchetype(c, ['ASSASSIN', 'DIVER']);

function tuneMarksman(p: RunePreset, laner: Champion | null, t: Threats, reasons: string[]): void {
  if (p.tree === 'Precision' && t.tanks >= 0.35) { p.rows[2] = 'Cut Down'; reasons.push('loadout.cutDown'); }
  if (p.keystone === 'Lethal Tempo' && isMeleeDiver(laner)) { p.keystone = 'Fleet Footwork'; reasons.push('loadout.fleet'); }
}

function isMeleeIntoRanged(cls: BuildClass, role: string | null, laner: Champion | null): boolean {
  const melee = ['bruiser', 'ap-bruiser', 'tank', 'assassin-ad'].includes(cls);
  return laner?.attackType === 'RANGED' && melee && role !== null && ['TOP', 'MIDDLE'].includes(role);
}

// Sustain against ranged poke; only a page that already uses Resolve can take it.
function takeSecondWind(p: RunePreset, reasons: string[]): void {
  if (p.sub === 'Resolve') p.subRunes[0] = 'Second Wind';
  if (p.tree === 'Resolve') p.rows[1] = 'Second Wind';
  if (p.sub === 'Resolve' || p.tree === 'Resolve') reasons.push('loadout.secondWind');
}

// The preset tuned for the lane opponent and the enemy threats; reasons are loadout.* keys.
export function tune(cls: BuildClass, role: string | null, laner: Champion | null, t: Threats, champ: Champion | null = null): { p: RunePreset; reasons: string[] } {
  const p = rolePreset(cls, role, champ);
  const reasons: string[] = [];
  if (cls === 'marksman') tuneMarksman(p, laner, t, reasons);
  if (isMeleeIntoRanged(cls, role, laner)) takeSecondWind(p, reasons);
  if (t.cc >= 2) { p.shards[2] = 5013; reasons.push('loadout.tenacity'); }
  return { p, reasons };
}
