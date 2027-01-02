// Generated from the engine crate (src-tauri/crates/engine): do not edit.
// `UPDATE_TYPES=1 cargo test -p engine` writes it again.

import type { Role } from '../data/types.ts';
import type { LearningEntry } from '../history/types.ts';
import type { HiddenBoots } from '../live/types.ts';
import type { TextKey } from '../shared/json.ts';

/**
 * A counter-pick reason; delta is what it brought to the score.
 */
export type Reason = { delta?: number, key: string, params?: Record<string, string | number>, };

/**
 * What stands behind a number counted from real matches.
 */
export type Evidence = { matches: number, 
/**
 * The truth is within this much of the number, 19 times in 20.
 */
margin: number, };

export type CounterPick = { id: string, 
/**
 * Matches in 100 it wins more than the usual pick of the lane, below zero for fewer.
 */
score: number, 
/**
 * Of the two lane opponents. None while the other is not known or they seldom met.
 */
measured: Evidence | null, reasons: Array<Reason>, };

export type RecommendedRunes = { primaryStyleId: number, subStyleId: number, selectedPerkIds: Array<number>, };

export type SkillOrder = { max: Array<string>, levels: Array<string> | null, };

export type Spells = { ids: Array<number>, };

export type Starter = { id: number, count: number, };

export type Boots = { id: number, upgrade: number | null, reasons: TextKey[], };

export type BuildItem = { id: number, stats?: Array<string>, owned?: boolean, reasons: TextKey[], };

export type Purchase = { id: number, cost: number, };

export type Part = { id: number, owned: boolean, cost: number, };

export type NextPurchase = { id: number, cost: number, buy: Purchase | null, parts: Array<Part>, reasons?: TextKey[], };

export type Build = { championId: string, enemyId: string | null, role?: Role, starters: Array<Starter>, boots: Boots | null, core: Array<BuildItem>, later: Array<BuildItem>, situational: Array<BuildItem>, full: Array<number>, order: Array<number>, runes: RecommendedRunes | null, spells: Spells, skills: SkillOrder, next?: NextPurchase | null, };

/**
 * One opponent, and what changes when the two meet.
 */
export type Matchup = { id: string, 
/**
 * More gold at 14 minutes than the two of them usually make, below zero for less.
 */
gold: number, measured: Evidence, };

/**
 * Only what real matches prove: both are empty in the lanes where who faces whom changes nothing
 * beyond the margin.
 */
export type Matchups = { strong: Array<Matchup>, weak: Array<Matchup>, };

export type NextSkill = { key: string, level: number, };

export type Answered<T> = { release: number, revision: number, answer: T, };

/**
 * Somebody in the match, as the client names them.
 */
export type SeatPick = { championId?: string | null, role?: string | null, };

export type TeamQuery = { me?: SeatPick | null, enemies?: Array<SeatPick | null> | null, };

/**
 * An upload of the saved matches.
 */
export type HistoryRequest = { entries: LearningEntry[], };

export type DraftSeat = { championId: string | null, role: Role | null, isMe: boolean, hovering: boolean, };

export type DraftRequest = { live: boolean, allies: Array<DraftSeat>, enemies: Array<DraftSeat>, bans: Array<string>, myRole: Role, marked: string | null, pool: Record<string, string[]>, mastery: Record<number, number>, pickableIds: number[], history: number, };

export type DraftBoard = { opponent: string | null, all: Array<CounterPick>, };

export type DraftFocusRequest = { draft: DraftRequest, focus: string | null, };

export type DraftFocus = { pick: CounterPick | null, build: Build | null, buildError: string | null, };

export type ChampionRequest = { championId: string, enemyId: string | null, enemyIds: Array<string>, role: Role | null, };

export type ChampionAnswer = { matchups: Matchups, build: Build | null, buildError: string | null, };

export type MatchMe = { championId: string | null, name: string, position: Role | null, items: number[], level: number, gold: number, abilities: Record<string, number> | null, hiddenBoots: HiddenBoots | null, runes: number[], takedowns: number | null, };

export type MatchAlly = { championId: string | null, name: string, position: Role | null, items: number[], };

export type MatchEnemy = { championId: string | null, position: Role | null, items: number[], };

export type MatchRequest = { me: MatchMe, allies: Array<MatchAlly>, enemies: Array<MatchEnemy>, minute: number, };

export type ItemOption = { id: number, cost: number, missing: number, buy: Purchase | null, reasons: TextKey[], stats: Array<string>, };

export type AdviceState = "starters" | "item" | "done";

export type Advice = { state: AdviceState, main: ItemOption | null, others: Array<ItemOption>, };

export type StepState = "owned" | "next" | "later" | "waiting";

export type StepPart = { id: number, owned: boolean, };

export type BuyStep = { id: number, state: StepState, cost: number, missing: number, parts: Array<StepPart>, reasons: TextKey[], stats: Array<string>, };

export type MatchAnswer = { role: Role, opponent: number | null, owned: Array<number>, build: Build, fullIds: Array<number>, nextSkill: NextSkill | null, starting: boolean, startersCost: number, advice: Advice, steps: Array<BuyStep>, situational: Array<ItemOption>, };

export type LoadingRequest = { team: TeamQuery, };

export type LoadingAnswer = { opponent: number | null, };

export type RolePick = { cellId: number, championId: string | null, role: Role | null, };

export type RolesRequest = { teams: Array<Array<RolePick>>, };

export type RolesAnswer = { teams: Record<number, Role>[], };
