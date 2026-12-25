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

export type CounterPick = { id: string, score: number, reasons: Array<Reason>, };

export type RunePage = { primaryStyleId: number, subStyleId: number, selectedPerkIds: Array<number>, };

export type RecommendedRunes = { primaryStyleId: number, subStyleId: number, selectedPerkIds: Array<number>, reasons: Array<string>, };

export type SkillOrder = { max: Array<string>, levels: Array<string> | null, known: boolean, };

export type Spells = { ids: Array<number>, reason: string, };

export type Starter = { id: number, count: number, };

export type Boots = { id: number, upgrade: number | null, reason: string, };

export type BuildItem = { id: number, stats?: Array<string>, owned?: boolean, reasons: TextKey[], };

export type Purchase = { id: number, cost: number, };

export type Part = { id: number, owned: boolean, cost: number, };

export type NextPurchase = { id: number, cost: number, buy: Purchase | null, parts: Array<Part>, reasons?: TextKey[], };

export type Build = { championId: string, enemyId: string | null, role?: Role, cls: BuildClass, style: ItemStyle, threats: TextKey[], starters: Array<Starter>, boots: Boots | null, core: Array<BuildItem>, situational: Array<BuildItem>, full: Array<number>, order: Array<number>, runes: RecommendedRunes | null, spells: Spells, skills: SkillOrder, next?: NextPurchase | null, };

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
 * A seat of the draft as the request names it.
 */
export type SeatPick = { championId?: string | null, role?: string | null, };

export type TeamQuery = { me?: SeatPick | null, allies?: Array<SeatPick | null> | null, enemies?: Array<SeatPick | null> | null, };

export type ClientPage = { primaryStyleId?: number, subStyleId?: number, selectedPerkIds: number[], spells?: number[], };

/**
 * An upload of the saved matches.
 */
export type HistoryRequest = { entries: LearningEntry[], };

/**
 * The pages to read before the build is final.
 */
export type WantedPages = { championKey: number, role: Role | null, };

export type Kit = { build: Build, guide: RuneGuide, };

/**
 * A kit, or why there is none: the rest of the screen still has its answer.
 */
export type KitAnswer = { kit: Kit | null, kitError: string | null, wantedPages: WantedPages | null, };

export type DraftSeat = { championId: string | null, role: Role | null, isMe: boolean, hovering: boolean, };

export type DraftRequest = { live: boolean, allies: Array<DraftSeat>, enemies: Array<DraftSeat>, bans: Array<string>, myRole: Role, marked: string | null, pool: Record<string, string[]>, overrides: Record<string, string[]>, mastery: Record<number, number>, pickableIds: number[], history: number, };

export type DraftBoard = { opponent: string | null, all: Array<CounterPick>, };

export type DraftFocusRequest = { draft: DraftRequest, focus: string | null, mine: string | null, pages: Record<string, ClientPage[]> | null, };

export type DraftFocus = { pick: CounterPick | null, notes: TeamNotes, briefs: Record<string, Brief | null>, kit: Kit | null, kitError: string | null, wantedPages: WantedPages | null, };

export type ChampionRequest = { championId: string, enemyId: string | null, enemyIds: Array<string>, role: Role | null, overrides: Record<string, string[]>, history: number, pages: Record<string, ClientPage[]> | null, };

export type ChampionAnswer = { matchups: Matchups, kit: Kit | null, kitError: string | null, wantedPages: WantedPages | null, };

export type MatchMe = { championId: string | null, name: string, position: Role | null, items: number[], level: number, gold: number, abilities: Record<string, number> | null, hiddenBoots: HiddenBoots | null, keystone: number | null, };

export type MatchAlly = { championId: string | null, name: string, items: number[], };

export type MatchEnemy = { championId: string | null, position: Role | null, items: number[], level: number | null, scores: Scores | null, keystone: number | null, };

export type MatchRequest = { me: MatchMe, allies: Array<MatchAlly>, enemies: Array<MatchEnemy>, buildGold: number, history: number, pages: Record<string, ClientPage[]> | null, };

export type ItemOption = { id: number, cost: number, missing: number, buy: Purchase | null, reasons: TextKey[], stats: Array<string>, };

export type AdviceState = "starters" | "item" | "done";

export type Advice = { state: AdviceState, main: ItemOption | null, others: Array<ItemOption>, };

export type StepState = "owned" | "next" | "later";

export type StepPart = { id: number, owned: boolean, };

export type BuyStep = { id: number, state: StepState, cost: number, missing: number, parts: Array<StepPart>, reasons: TextKey[], stats: Array<string>, };

export type MatchAnswer = { role: Role, opponent: number | null, owned: Array<number>, build: Build, fullIds: Array<number>, nextSkill: NextSkill | null, starting: boolean, startersCost: number, advice: Advice, steps: Array<BuyStep>, situational: Array<ItemOption>, guide: RuneGuide, wantedPages: WantedPages | null, };

export type LoadingRequest = { team: TeamQuery, opponent: SeatPick | null, };

export type LoadingAnswer = { notes: TeamNotes, keystone: EnemyKeystone | null, headlineTip: TextKey | null, };

export type RolePick = { cellId: number, championId: string | null, role: Role | null, };

export type RolesRequest = { teams: Array<Array<RolePick>>, };

export type RolesAnswer = { teams: Record<number, Role>[], };
