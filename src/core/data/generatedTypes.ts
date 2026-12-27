// Generated from the gamedata crate (src-tauri/crates/gamedata): do not edit.
// `UPDATE_TYPES=1 cargo test -p gamedata` writes it again.

/** The layout of the database: a base of another one is not read. */
export const SCHEMA = 8;

export type Role = 'TOP' | 'JUNGLE' | 'MIDDLE' | 'BOTTOM' | 'SUPPORT';

/**
 * Fields older databases lack are optional.
 */
export type DbMeta = {
  schema?: number,
  version: string,
  languages?: Array<string>,
  builtAt: string,
  champions: number,
  items: number,
  failures?: number,
};

export type DamageType = "AD" | "AP";

export type ChampionSpell = {
  key: string,
  cooldown: string,
  cost: string,
  range: string,
  maxrank: number,
  icon: string,
  labels: Array<string>,
};

/**
 * Damage ratios in % of AP / AD summed over the abilities at maximum rank, then counts of the
 * abilities (passive included) that work through basic attacks, apply on-hit effects, grant
 * attack speed, mention critical strikes and mention critical strike chance.
 */
export type ChampionScaling = {
  ap: number,
  ad: number,
  attack: number,
  onHit: number,
  attackSpeed: number,
  crit: number,
  critChance: number,
};

export type Champion = {
  id: string,
  key: number,
  tags: Array<string>,
  resource: string,
  info: Record<string, number>,
  stats: Record<string, number>,
  positions: Role[],
  /**
   * % of games per position; null when the champion has no play rates.
   */
  positionRates: Partial<Record<Role, number>> | null,
  archetypes: Array<string>,
  attackType: string,
  damageType: DamageType,
  ratings: Record<string, number>,
  passiveIcon: string,
  spells: Array<ChampionSpell>,
  /**
   * Ability trait counts (hardCC, dash, heal…) plus range figures.
   */
  traits: Record<string, number>,
  /**
   * Missing for champions the fork of Meraki's champions file does not list.
   */
  scaling?: ChampionScaling,
  icon: string,
};

export type ItemFeatures = {
  stats: Record<string, number>,
  flags: Record<string, boolean>,
  passives: Array<string>,
  /**
   * Numbers of the effects, computed from the game's item records: onHit (damage per attack), spellblade
   * (% base AD), targetHp (% of the target's health), amp (% increased damage), armorShred /
   * mrShred / penPct (%), apMult (%).
   */
  values?: Record<string, number>,
};

/**
 * One passive or active of an item in full, with its numbers, in the language of its texts file.
 */
export type ItemEffectText = { name: string, text: string, active?: boolean };

export type Item = {
  id: number,
  nameEn: string,
  gold: { base: number; total: number; sell: number; purchasable?: boolean },
  tags: Array<string>,
  from: Array<number>,
  into: Array<number>,
  category: string,
  features: ItemFeatures,
  icon: string,
};

export type Rune = { id: number, key: string, nameEn: string, icon: string };

export type RuneTree = {
  id: number,
  key: string,
  nameEn: string,
  icon: string,
  slots: Array<Array<Rune>>,
};

/**
 * A stat shard, which Data Dragon does not list.
 */
export type Shard = { id: number, icon: string };

export type RuneData = { trees: Array<RuneTree>, shards: Array<Shard> };

export type SummonerSpell = { id: number, key: string, nameEn: string, cooldown: string, icon: string };

/**
 * The language-independent database files as stored on disk.
 */
export type RawDatabase = {
  meta: DbMeta | null,
  champions: Array<Champion>,
  items: Array<Item>,
  runes: RuneData,
  summoners: Array<SummonerSpell>,
};

export type PassiveText = { name: string, description: string };

export type SpellText = { name: string, description: string, costType: string };

export type ChampionTexts = {
  name: string,
  title: string,
  blurb: string,
  allytips: Array<string>,
  enemytips: Array<string>,
  passive: PassiveText,
  spells: Array<SpellText>,
};

export type ItemText = {
  name: string,
  plaintext: string,
  description: string,
  /**
   * The passives and actives with their numbers. Missing for items without effects and for
   * those with a number the builder cannot work out: the description is all there is then.
   */
  effects?: Array<ItemEffectText>,
};

export type RuneText = {
  name: string,
  /**
   * Rune trees have a name only.
   */
  description?: string,
};

export type SummonerText = { name: string, description: string };

/**
 * Items and runes are keyed by their numeric ids (written in numeric order); champions by id
 * and summoner spells by the number Riot calls their key.
 */
export type DbTexts = {
  champions: Record<string, ChampionTexts>,
  items: Record<number, ItemText>,
  runes: Record<number, RuneText>,
  summoners: Record<string, SummonerText>,
};

/**
 * What was found of a champion in a lane.
 */
export type Verdict = "passes" | "ties" | "loses" | "measuring";

/**
 * `wins` is how many more matches in 100 are won by whoever builds as the engine says, and
 * `margin` half the width of the interval that holds the truth 19 times in 20. Missing where too
 * few matches were seen to tell.
 */
export type ProgressLane = {
  verdict: Verdict,
  wins?: number,
  margin?: number,
  matches: number,
  /**
   * The engine recommends something that almost nobody has done: there is nothing to judge it by.
   */
  untried?: boolean,
};

export type ProgressTotal = { wins: number, margin: number };

export type ProgressTier = { wins: number, margin: number, matches: number };

export type ProgressReading = {
  /**
   * The day it was measured, as 2026-12-31.
   */
  at: string,
  patch: string,
  matches: number,
  total: ProgressTotal,
  tiers: Record<string, ProgressTier>,
  /**
   * By champion id, then by lane: one of `ROLES` in lower case.
   */
  champions: Record<string, Record<string, ProgressLane>>,
};

/**
 * The readings, from the oldest to the newest.
 */
export type ProgressFile = { readings: Array<ProgressReading> };
