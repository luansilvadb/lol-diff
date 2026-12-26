// Generated from the engine crate (src-tauri/crates/engine): do not edit.
// `UPDATE_TYPES=1 cargo test -p engine` writes it again.

import type { Role } from '../data/types.ts';
import type { LearningEntry } from '../history/types.ts';
import type { HiddenBoots, Scores } from '../live/types.ts';
import type { TextKey } from '../shared/json.ts';

export type BuildClass = "marksman" | "mage-burst" | "mage-battle" | "mage-artillery" | "assassin-ad" | "bruiser" | "ap-bruiser" | "tank" | "enchanter" | "support-tank";

export type ItemStyle = "marksman" | "mage-burst" | "mage-battle" | "mage-artillery" | "assassin-ad" | "bruiser" | "ap-bruiser" | "tank" | "enchanter" | "support-tank" | "onhit" | "crit-fighter" | "ap-attacker" | "caster-ad";

/**
 * A counter-pick reason; delta is the score change it brought.
 */
export type Reason = { delta?: number, key: string, params?: Record<string, string | number>, };

export type CounterPick = { id: string, 
/**
 * 0 to 100; the usual pick of the lane has 50.
 */
score: number, reasons: Array<Reason>, };

export type RecommendedRunes = { primaryStyleId: number, subStyleId: number, selectedPerkIds: Array<number>, reasons: Array<string>, };

export type SkillOrder = { max: Array<string>, levels: Array<string> | null, };

export type Spells = { ids: Array<number>, };

export type Starter = { id: number, count: number, };

export type Boots = { id: number, upgrade: number | null, reasons: TextKey[], };

export type BuildItem = { id: number, stats?: Array<string>, owned?: boolean, reasons: TextKey[], };

export type Purchase = { id: number, cost: number, };

export type Part = { id: number, owned: boolean, cost: number, };

export type NextPurchase = { id: number, cost: number, buy: Purchase | null, parts: Array<Part>, reasons?: TextKey[], };

export type Build = { championId: string, enemyId: string | null, role?: Role, cls: BuildClass, style: ItemStyle, threats: TextKey[], starters: Array<Starter>, boots: Boots | null, core: Array<BuildItem>, later: Array<BuildItem>, situational: Array<BuildItem>, full: Array<number>, order: Array<number>, runes: RecommendedRunes | null, spells: Spells, skills: SkillOrder, next?: NextPurchase | null, };

export type Matchups = { strong: Array<string>, weak: Array<string>, };

export type NextSkill = { key: string, level: number, };

export type Brief = { key: string, traits: Array<string>, };

export type AllyTip = { championId: string, role: string | null, tips: TextKey[], };

export type Composition = { style: string, plan: TextKey[], warnings: TextKey[], enemyLine: TextKey, };

export type Compositions = { allies: Composition | null, enemies: Composition | null, };

export type TeamNotes = { briefs: Record<string, Brief | null>, allyTips: Array<AllyTip>, composition: Compositions, };

export type KeystoneTip = { id: number, use: string, watch: string, };

export type EnemyKeystone = { championId: string, role: string | null, keystone: number | null, predicted: boolean, watch: string | null, };

export type RuneGuide = { tips: Record<number, KeystoneTip>, enemies: Array<EnemyKeystone>, };

export type Answered<T> = { release: number, revision: number, answer: T, };

/**
 * An item someone holds, and the minute it was first seen when somebody was watching.
 */
export type SeenItem = { id: number, since?: number, };

/**
 * One of the ten. What is absent is not known.
 */
export type ItemSeat = { champion?: string, role?: string, level?: number, items?: Array<SeenItem>, 
/**
 * Alone, the rest of the page is what the champion usually takes.
 */
keystone?: number, 
/**
 * The six runes, the keystone first.
 */
runes?: Array<number>, shards?: Array<number>, spells?: Array<number>, ranks?: [number, number, number, number], };

/**
 * The recommendation before this one and the state of the match it was weighed against.
 */
export type LastPlan = { order: Array<number>, minute: number, earned: number, owned: Array<number>, towersDown: number, goldLead: number, leads: Array<number>, enemyItems: number, };

export type ItemQuestion = { minute: number, me: ItemSeat, allies: Array<ItemSeat>, enemies: Array<ItemSeat>, 
/**
 * Gold not spent yet.
 */
gold?: number, 
/**
 * Of both sides.
 */
towersDown?: number, inBase?: boolean, 
/**
 * Minute of my last purchase.
 */
lastPurchase?: number, previous?: LastPlan, };

export type Progress = "quick" | "runes" | "items" | "whole";

/**
 * The screens that ask before a match: each waits for its own latest question only.
 */
export type Asker = "page" | "draft" | "details";

export type Worked = { progress: Progress, 
/**
 * The question the items answer, whole: with the same database it can be asked again.
 */
question?: ItemQuestion, };

/**
 * A seat of the draft as the request names it.
 */
export type SeatPick = { championId?: string | null, role?: string | null, };

export type TeamQuery = { me?: SeatPick | null, allies?: Array<SeatPick | null> | null, enemies?: Array<SeatPick | null> | null, };

export type ClientPage = Record<symbol, never>;

/**
 * An upload of the saved matches.
 */
export type HistoryRequest = { entries: LearningEntry[], };

export type Kit = { build: Build, guide: RuneGuide, };

export type DraftSeat = { championId: string | null, role: Role | null, isMe: boolean, hovering: boolean, };

export type DraftRequest = { live: boolean, allies: Array<DraftSeat>, enemies: Array<DraftSeat>, bans: Array<string>, myRole: Role, marked: string | null, pool: Record<string, string[]>, mastery: Record<number, number>, pickableIds: number[], history: number, };

export type DraftBoard = { opponent: string | null, all: Array<CounterPick>, };

export type DraftFocusRequest = { draft: DraftRequest, focus: string | null, mine: string | null, pages: Record<string, ClientPage[]> | null, };

export type DraftFocus = { pick: CounterPick | null, notes: TeamNotes, briefs: Record<string, Brief | null>, kit: Kit | null, kitError: string | null, items: Worked, };

export type ChampionRequest = { championId: string, enemyId: string | null, enemyIds: Array<string>, role: Role | null, };

export type ChampionAnswer = { matchups: Matchups, kit: Kit | null, kitError: string | null, items: Worked, };

export type MatchMe = { championId: string | null, name: string, position: Role | null, items: number[], level: number, gold: number, abilities: Record<string, number> | null, hiddenBoots: HiddenBoots | null, keystone: number | null, runes: number[], spells: Array<number | null>, dead: boolean, };

export type MatchAlly = { championId: string | null, name: string, position: Role | null, items: number[], level: number | null, keystone: number | null, spells: Array<number | null>, };

export type MatchEnemy = { championId: string | null, position: Role | null, items: number[], level: number | null, scores: Scores | null, keystone: number | null, spells: Array<number | null>, };

export type MatchRequest = { me: MatchMe, allies: Array<MatchAlly>, enemies: Array<MatchEnemy>, buildGold: number, minute: number, towersDown: number | null, };

export type ItemOption = { id: number, cost: number, missing: number, buy: Purchase | null, reasons: TextKey[], stats: Array<string>, };

export type AdviceState = "starters" | "item" | "done";

export type Advice = { state: AdviceState, main: ItemOption | null, others: Array<ItemOption>, };

export type StepState = "owned" | "next" | "later";

export type StepPart = { id: number, owned: boolean, };

export type BuyStep = { id: number, state: StepState, cost: number, missing: number, parts: Array<StepPart>, reasons: TextKey[], stats: Array<string>, };

export type MatchAnswer = { role: Role, opponent: number | null, owned: Array<number>, build: Build, fullIds: Array<number>, nextSkill: NextSkill | null, starting: boolean, startersCost: number, advice: Advice, steps: Array<BuyStep>, situational: Array<ItemOption>, guide: RuneGuide, items: Worked, };

export type LoadingRequest = { team: TeamQuery, };

export type LoadingAnswer = { notes: TeamNotes, opponent: number | null, keystone: EnemyKeystone | null, headlineTip: TextKey | null, };

export type RolePick = { cellId: number, championId: string | null, role: Role | null, };

export type RolesRequest = { teams: Array<Array<RolePick>>, };

export type RolesAnswer = { teams: Record<number, Role>[], };

/**
 * With it the same card can be made again from a file: it asks nothing of the screen.
 */
export type WhyRequest = { 
/**
 * The question the recommendation answered.
 */
question: ItemQuestion, 
/**
 * The recommendation, in the order of purchase.
 */
order: Array<number>, 
/**
 * The item asked about; null for the build as a whole.
 */
item: number | null, };

export type FactorKind = "enemy" | "allies" | "gold" | "lead";

/**
 * Something of the match.
 */
export type WhyFactor = { kind: FactorKind, champion: string | null, weight: number, 
/**
 * What it weighs in each of `WhyCard::fights`.
 */
fights: [number, number, number], };

/**
 * Something of the item: its stats or one of its effects; of a build, one of its items.
 */
export type WhyPart = { 
/**
 * The item, in a build.
 */
item: number | null, 
/**
 * The effect, in English.
 */
effect: string | null, 
/**
 * Its place among those the texts tell of the item, for its name in other languages.
 */
place: number | null, weight: number, 
/**
 * What it weighs in each of `WhyCard::fights`.
 */
fights: [number, number, number], };

export type WhySecond = { id: number, 
/**
 * How far behind it is, in words.
 */
key: string, };

export type WhyCard = { 
/**
 * Whether the fights have been asked: until then every weight is 0.
 */
known: boolean, factors: Array<WhyFactor>, 
/**
 * Lane trades, encounters and team fights.
 */
fights: [number, number, number], parts: Array<WhyPart>, 
/**
 * The two that weigh most, each as a part of one sentence.
 */
because: TextKey[], second: WhySecond | null, };
