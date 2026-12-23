// What the enemy threats add to or take from an item's value for an item style. Each reason has
// the translation key shown to the player; the order they are added in decides ties when sorted.
import type { Item } from '../../data/types.ts';
import type { ItemStyle, Threats } from '../types.ts';
import { effectScale } from './itemEffects.ts';
import { WEIGHTS } from './weights.ts';

export interface SituationalReason { v: number; key: string; params?: Record<string, number> }

// Records a reason; one worth nothing is left out.
type Add = (v: number, key: string, params?: Record<string, number>) => void;

const FRONTLINE: ItemStyle[] = ['tank', 'support-tank', 'bruiser', 'ap-bruiser'];
const NO_DAMAGE: ItemStyle[] = ['enchanter', 'support-tank', 'tank'];
const isSquishy = (cls: ItemStyle) => !FRONTLINE.includes(cls);

// How far `x` is over `from`, in steps, up to 3; a sliver over is not a reason yet.
const over = (x: number, from: number, step: number) => { const v = Math.min(3, (x - from) / step); return v >= 0.25 ? v : 0; };

// An ally's Grievous Wounds already covers most of the healing.
function addGrievous(add: Add, item: Item, t: Threats) {
  if (item.features.flags.grievous && t.healing >= 0.3) add((3 * t.healing + 1) * (t.allyGrievous ? 0.4 : 1), 'build.grievous');
}

// In a match the enemies' real stats decide which penetration pays off.
function addAgainstDefence(add: Add, item: Item, cls: ItemStyle, d: NonNullable<Threats['defence']>) {
  const f = item.features.flags;
  const s = item.features.stats;
  // Penetration from a passive counts too (Terminus), and so does reducing the resistance.
  const pen = !!(item.features.values && item.features.values.penPct);
  if (WEIGHTS[cls].ad && (s.armorPen || f.armorShred || pen)) add(over(d.armor, 90, 30), 'build.penVsArmor', { armor: d.armor });
  if (WEIGHTS[cls].ap && (s.magicPen || f.mrShred || pen)) add(over(d.mr, 55, 20), 'build.penVsMr', { mr: d.mr });
  if (f.maxHpDamage) add(over(d.hp, 2400, 500) * effectScale(item, 'maxHpDamage'), 'build.vsHealth', { hp: d.hp });
}

// Without live stats, as in champion select, the share of tanks decides.
function addAgainstTanks(add: Add, item: Item, tanks: number) {
  const f = item.features.flags;
  const s = item.features.stats;
  if ((s.armorPen || s.magicPen || f.maxHpDamage || f.armorShred || f.mrShred) && tanks >= 0.35) add(2.5 * tanks, 'build.penVsTanks');
}

function addPenetration(add: Add, item: Item, cls: ItemStyle, t: Threats) {
  if (NO_DAMAGE.includes(cls)) return;
  if (t.defence) addAgainstDefence(add, item, cls, t.defence);
  else addAgainstTanks(add, item, t.tanks);
}

const resistanceValue = (share: number, cls: ItemStyle, pen: number) => 2 * share * (isSquishy(cls) ? 0.7 : 1) * (1 - 0.4 * pen);

// Resistances lose value against enemies who bought penetration.
function addResistances(add: Add, item: Item, cls: ItemStyle, t: Threats) {
  const s = item.features.stats;
  if (s.armor && t.ad >= 0.6) add(resistanceValue(t.ad, cls, t.pen ? t.pen.armor : 0), 'build.armor');
  if (s.mr && t.ap >= 0.5) add(resistanceValue(t.ap, cls, t.pen ? t.pen.magic : 0), 'build.mr');
}

// Healing is cut by the enemies' Grievous Wounds.
function addHealingCut(add: Add, item: Item, t: Threats) {
  const f = item.features.flags;
  const s = item.features.stats;
  if ((s.lifesteal || s.omnivamp || f.healSelf) && (t.antiHeal || 0) >= 0.4) add(-1.5 * (t.antiHeal || 0), 'build.healingCut');
}

function addBurstAnswers(add: Add, item: Item, cls: ItemStyle, t: Threats) {
  const f = item.features.flags;
  const burst = t.burstAD + t.burstAP;
  if (f.stasis && burst >= 0.25) add(2.5, 'build.stasis');
  if ((f.revive || f.lifeline) && burst >= 0.25 && isSquishy(cls)) add(2, 'build.surviveBurst');
}

// Effects that each answer one particular threat.
function addCounters(add: Add, item: Item, t: Threats) {
  const f = item.features.flags;
  const s = item.features.stats;
  if (f.spellshield && t.ap >= 0.5) add(1.5, 'build.spellshield');
  if ((f.cleanse || s.tenacity) && t.cc >= 1.6) add(2, 'build.cleanse');
  if ((f.antiAttackSpeed || f.blockAttacks || f.thorns || f.antiCrit) && t.autoAttack >= 0.4) add(2 * t.autoAttack + 0.5, 'build.antiAuto');
  if (f.antiShield && t.shields >= 0.3) add(2, 'build.antiShield');
}

export function situational(item: Item, cls: ItemStyle, t: Threats): SituationalReason[] {
  const reasons: SituationalReason[] = [];
  const add: Add = (v, key, params) => { if (v) reasons.push({ v, key, ...(params ? { params } : {}) }); };
  addGrievous(add, item, t);
  addPenetration(add, item, cls, t);
  addResistances(add, item, cls, t);
  addHealingCut(add, item, t);
  addBurstAnswers(add, item, cls, t);
  addCounters(add, item, t);
  return reasons;
}
