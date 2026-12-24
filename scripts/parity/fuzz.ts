// Temporary. Made-up databases that reach every rule: champions with any mix of archetypes,
// ratings and scaling under known and unknown ids, items with any mix of stats and effects
// under the names the rules look for.
import fs from 'node:fs';
import type { RawDatabase, Role } from '../../src/core/data/types.ts';
import { ROLES } from '../../src/core/data/types.ts';
import { CHAMPIONS } from '../../src/core/engine/knowledge/champions.ts';
import { COUNTERS } from '../../src/core/engine/knowledge/counters.ts';
import { BRIEFS } from '../../src/core/engine/knowledge/tips.ts';
import type { Random } from './random.ts';

const ARCHETYPES = ['ENCHANTER', 'CATCHER', 'WARDEN', 'VANGUARD', 'JUGGERNAUT', 'DIVER', 'SKIRMISHER', 'ASSASSIN', 'BURST',
  'BATTLEMAGE', 'ARTILLERY', 'MARKSMAN', 'SPECIALIST', 'TANK', 'FIGHTER', 'MAGE', 'SUPPORT'];
const LABELS = ['Damage', 'Cooldown', 'Heal', 'Shield', 'Slow', 'Mana Cost', 'Shield Strength', 'Total Damage', 'Heal Percentage'];
const FLAGS = ['onHitDamage', 'spellblade', 'burn', 'onHitAmp', 'manaScaling', 'apMultiplier', 'damageAmp', 'maxHpDamage',
  'armorShred', 'mrShred', 'execute', 'healSelf', 'shieldSelf', 'slowOnHit', 'grievous', 'stasis', 'lifeline', 'revive',
  'spellshield', 'cleanse', 'antiAttackSpeed', 'blockAttacks', 'thorns', 'antiCrit', 'antiShield'];
const STATS: [string, number[]][] = [['ad', [10, 40, 60, 80]], ['ap', [20, 60, 120, 140]], ['armor', [25, 45, 80]], ['mr', [25, 40, 80]],
  ['hp', [150, 400, 800, 1000]], ['as', [10, 25, 40, 55]], ['crit', [0, 15, 25]], ['haste', [10, 20, 40]], ['lethality', [10, 18, 30]],
  ['armorPen', [20, 30, 45]], ['magicPen', [20, 40]], ['magicPenFlat', [12, 18, 25]], ['lifesteal', [8, 12, 20]], ['omnivamp', [6, 10, 20]],
  ['mana', [240, 600]], ['manaRegen', [50, 100]], ['hpRegen', [100]], ['hsp', [8, 12]], ['tenacity', [20, 30]], ['msPct', [4, 7]],
  ['critDmg', [30, 40]]];
const PASSIVES = ['ACTIVE', 'Spellblade', 'Lifeline', 'Annul', 'Fissure', 'Manaflow', 'Immolate'];
const NAMES = ["Doran's Ring", "Doran's Shield", "Doran's Blade", 'World Atlas', 'Health Potion', 'Mosstomper Seedling',
  'Gustwalker Hatchling', 'Scorchclaw Pup', "Mercury's Treads", 'Plated Steelcaps', "Berserker's Greaves", "Sorcerer's Shoes",
  'Ionian Boots of Lucidity'];
const CATEGORIES = ['legendary', 'legendary', 'legendary', 'legendary', 'legendary', 'boots', 'boots-upgrade', 'component',
  'component', 'starter', 'support', 'trinket', 'consumable', 'epic', 'basic'];
const RATINGS = ['damage', 'toughness', 'control', 'mobility', 'utility', 'difficulty'];
const TRAITS = ['hardCC', 'dash', 'heal', 'shield', 'longRange', 'percentHp', 'trueDamage', 'untargetable', 'stealth', 'execute'];
const BASE_STATS = ['armor', 'armorperlevel', 'spellblock', 'spellblockperlevel', 'hp', 'hpperlevel', 'attackrange'];

// The names the core bonus looks for, read from the rule's own source.
const source = fs.readFileSync(new URL('../../src/core/engine/builds/itemScoring.ts', import.meta.url), 'utf8');
const block = source.slice(source.indexOf('const CLASS_CORE'), source.indexOf('export function coreBonus'));
const CORE = [...block.matchAll(/'([A-Z][^'\n]*?)'(?=[,\]])|"([^"\n]+)"/g)].map((m) => m[1] ?? m[2]);

const KNOWN = [...new Set([...Object.keys(CHAMPIONS), ...Object.keys(COUNTERS), ...Object.keys(BRIEFS)])];

const map = (rng: Random, keys: string[], value: () => number) => Object.fromEntries(keys.map((k) => [k, value()]));

function champion(rng: Random, id: string, key: number) {
  const roles = rng.sample(ROLES, rng.pick([0, 1, 1, 2, 2, 3]));
  const spells = rng.list(rng.chance(0.9) ? 4 : rng.int(6), () => 0).map((_, i) => ({
    key: rng.chance(0.97) ? ['Q', 'W', 'E', 'R', 'X', 'Y'][i] : rng.pick(['Q', 'X', '']),
    cooldown: '', cost: '', range: '', icon: '',
    maxrank: rng.chance(0.95) ? (i === 3 ? 3 : 5) : rng.pick([1, 3, 5, 6]),
    labels: rng.list(rng.int(5), () => rng.pick(LABELS)),
  }));
  const out: Record<string, unknown> = {
    id, key, tags: rng.sample(['Marksman', 'Support', 'Mage', 'Assassin', 'Fighter', 'Tank'], rng.int(3)),
    resource: rng.pick(['MANA', 'MANA', 'ENERGY', 'NONE', 'FURY']), info: {},
    stats: map(rng, BASE_STATS, () => (rng.chance(0.2) ? rng.next() * 700 : rng.between(1, 700))),
    positions: roles,
    positionRates: rng.chance(0.4) ? null : map(rng, rng.sample(ROLES, rng.int(6)), () => (rng.chance(0.2) ? 0 : rng.next() * 100)),
    archetypes: rng.sample(ARCHETYPES, rng.pick([0, 1, 2, 2, 3, 4])),
    attackType: rng.pick(['MELEE', 'RANGED']), damageType: rng.pick(['AD', 'AP']),
    ratings: map(rng, RATINGS, () => rng.int(4)), passiveIcon: '', spells,
    traits: map(rng, TRAITS, () => rng.pick([0, 0, 0, 1, 2, 3])), icon: '',
  };
  if (rng.chance(0.8)) {
    const count = () => rng.pick([0, 0, 1, 2, 3, 4]);
    out.scaling = { ap: rng.pick([0, 50, 300, 500, rng.int(900)]), ad: rng.pick([0, 50, 299, 300, 500, rng.int(900)]),
      attack: count(), onHit: count(), attackSpeed: count(), crit: rng.pick([0, 0, 1]), critChance: rng.pick([0, 0, 1]) };
  }
  return out;
}

function item(rng: Random, id: number, earlier: number[]) {
  const stats = Object.fromEntries(rng.sample(STATS, rng.int(6)).map(([name, values]) => [name, rng.pick(values)]));
  const total = rng.pick([50, 300, 400, 875, 1100, 1300, 2600, 2900, 3400, rng.int(4000)]);
  const values = () => Object.fromEntries(rng.sample(['onHit', 'spellblade', 'targetHp', 'amp', 'armorShred', 'mrShred', 'apMult', 'penPct'],
    rng.int(5)).map((k) => [k, rng.pick([0, 3, 6, 10, 30, 40, 175, 400, rng.next() * 60])]));
  const features: Record<string, unknown> = {
    stats, flags: Object.fromEntries(rng.sample(FLAGS, rng.int(5)).map((f) => [f, rng.chance(0.95)])),
    passives: rng.sample(PASSIVES, rng.pick([0, 0, 1, 2])),
  };
  if (rng.chance(0.6)) features.values = values();
  return {
    id, nameEn: rng.chance(0.45) ? rng.pick(CORE) : rng.chance(0.4) ? rng.pick(NAMES) : `Item ${id}`,
    gold: { base: Math.floor(total / rng.pick([2, 3, 4])), total, sell: Math.floor(total * 0.7), purchasable: true },
    tags: [], from: earlier.length && rng.chance(0.6) ? rng.sample(earlier, rng.between(1, 3)) : [],
    into: earlier.length && rng.chance(0.2) ? rng.sample(earlier, 1) : [],
    category: rng.pick(CATEGORIES), features, icon: '',
  };
}

export function fuzz(rng: Random, base: RawDatabase): RawDatabase {
  const ids = [...rng.sample(KNOWN, 24), ...rng.list(8, () => 0).map((_, i) => `Fuzz${i}`)];
  const champions = ids.map((id, i) => champion(rng, id, rng.chance(0.03) ? 1 : 100 + i));
  const special = rng.sample([1001, 2422, 3340, 2003, 3005, 3010], rng.int(4));
  const itemIds: number[] = [];
  const items = rng.list(rng.between(30, 90), () => 0).map((_, i) => {
    const id = special[i] ?? (rng.chance(0.03) && itemIds.length ? rng.pick(itemIds) : 4000 + i);
    const made = item(rng, id, itemIds.filter((other) => other < id));
    itemIds.push(id);
    return made;
  });
  // A few items built from parts the database does not have.
  if (items.length && rng.chance(0.5)) items[0].from = [123456, ...items[0].from];
  const summoners = rng.chance(0.8) ? base.summoners : rng.sample(base.summoners, rng.int(5));
  return { meta: base.meta, champions, items, runes: base.runes, summoners } as unknown as RawDatabase;
}

export const fuzzRoles: Role[] = ROLES;
