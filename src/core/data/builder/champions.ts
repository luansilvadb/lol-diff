// Data Dragon champions (championFull.json) plus Meraki positions, archetypes and ratings, as
// the app's language-independent champion records and their translated texts.
import type { RawJson } from '../../shared/json.ts';
import { championScaling } from '../championScaling.ts';
import { extractChampionTraits, plain } from '../parse.ts';
import type { Champion, ChampionSpell, ChampionTexts, Role } from '../types.ts';

const SPELL_KEYS = ['Q', 'W', 'E', 'R'];
const TAG_POSITION: Record<string, Role> = { Marksman: 'BOTTOM', Support: 'SUPPORT', Mage: 'MIDDLE', Assassin: 'MIDDLE', Fighter: 'TOP', Tank: 'TOP' };

function fallbackPositions(tags: string[]): Role[] {
  return [...new Set(tags.map((t) => TAG_POSITION[t]).filter(Boolean))];
}

// Positions ordered by how often the champion is played there (most popular first).
function positionsOf(en: RawJson, meraki: RawJson, rates: RawJson): Pick<Champion, 'positions' | 'positionRates'> {
  const base: Role[] = meraki && meraki.positions.length ? meraki.positions : fallbackPositions(en.tags);
  if (!rates) return { positions: base, positionRates: null };
  const positionRates: Partial<Record<Role, number>> = {};
  for (const [pos, v] of Object.entries<RawJson>(rates)) positionRates[(pos === 'UTILITY' ? 'SUPPORT' : pos) as Role] = Math.round((v.playRate || 0) * 100) / 100;
  const rated = (Object.keys(positionRates) as Role[]).filter((p) => (positionRates[p] || 0) > 0);
  const positions = [...new Set([...rated, ...base])].sort((a, b) => (positionRates[b] || 0) - (positionRates[a] || 0));
  return { positions, positionRates };
}

function damageTypeOf(en: RawJson, meraki: RawJson): Champion['damageType'] {
  if (meraki && meraki.adaptiveType) return meraki.adaptiveType === 'MAGIC_DAMAGE' ? 'AP' : 'AD';
  return en.info.magic > en.info.attack ? 'AP' : 'AD';
}

// Meraki's ratings; for a missing one, Data Dragon's score where it has one, else a middling 2.
function ratingsOf(en: RawJson, meraki: RawJson): Champion['ratings'] {
  const r = (meraki && meraki.attributeRatings) || {};
  return {
    damage: r.damage || Math.ceil(Math.max(en.info.attack, en.info.magic) / 3.4),
    toughness: r.toughness || Math.ceil(en.info.defense / 3.4),
    control: r.control || 2,
    mobility: r.mobility || 2,
    utility: r.utility || 2,
    difficulty: r.difficulty || Math.ceil(en.info.difficulty / 3.4),
  };
}

function spellOf(spell: RawJson, idx: number): ChampionSpell {
  return {
    key: SPELL_KEYS[idx], cooldown: spell.cooldownBurn, cost: spell.costBurn, range: spell.rangeBurn, maxrank: spell.maxrank, icon: `img/spell/${spell.image.full}`,
    labels: ((spell.leveltip && spell.leveltip.label) || []).map((l: string) => l.replace(/@[^@]+@\s*/g, '').trim()),
  };
}

export function buildChampion(en: RawJson, meraki: RawJson, rates: RawJson): Champion {
  const scaling = championScaling(meraki);
  return {
    id: en.id,
    key: Number(en.key),
    tags: en.tags,
    resource: meraki ? meraki.resource : (en.partype === 'Mana' ? 'MANA' : 'NONE'),
    info: en.info,
    stats: en.stats,
    ...positionsOf(en, meraki, rates),
    archetypes: meraki ? meraki.roles : en.tags.map((t: string) => t.toUpperCase()),
    attackType: meraki ? meraki.attackType : (en.stats.attackrange > 300 ? 'RANGED' : 'MELEE'),
    damageType: damageTypeOf(en, meraki),
    ratings: ratingsOf(en, meraki),
    passiveIcon: `img/passive/${en.passive.image.full}`,
    spells: en.spells.map(spellOf),
    traits: extractChampionTraits(en),
    ...(scaling ? { scaling } : {}),
    icon: `img/champion/${en.id}.png`,
  };
}

export function championTexts(loc: RawJson): ChampionTexts {
  return {
    name: loc.name,
    title: loc.title,
    blurb: plain(loc.blurb),
    allytips: loc.allytips || [],
    enemytips: loc.enemytips || [],
    passive: { name: loc.passive.name, description: plain(loc.passive.description) },
    spells: loc.spells.map((s: RawJson) => ({ name: s.name, description: plain(s.description), costType: plain(s.costType || '') })),
  };
}
