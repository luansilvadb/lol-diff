// The list of the Matches tab: the account's row of each game, counted per game type, filtered,
// sorted and grouped. The champion names come from the caller, so no database is needed here.
import { playerOf } from '../../core/matches/gameRows.ts';
import type { CompactGame, CompactPlayer } from '../../core/matches/types.ts';
import { QUEUE_TYPES } from './historyModel.ts';

export interface MatchFilters { type: string; champ: string | null; sort: string; open: number[] }
export interface MatchRowData { g: CompactGame; p: CompactPlayer }
export interface MatchGroup { key: string | null; rows: MatchRowData[]; wins: number }
export interface MatchList {
  // Every game with a known participant, whatever the filters; `shown` is what they leave.
  total: number;
  counts: Record<string, number>;
  shown: number;
  wins: number;
  groups: MatchGroup[];
}

// In the order the selector shows them.
export const SORT_KEYS = ['new', 'old', 'kda', 'long', 'champion', 'type'] as const;
type SortKey = (typeof SORT_KEYS)[number];
type ChampName = (id: string | null) => string;
type Compare = (a: MatchRowData, b: MatchRowData) => number;

const newest: Compare = (a, b) => b.g.created - a.g.created;
const kda = ({ p }: MatchRowData) => (p.k + p.a) / Math.max(1, p.d);
const winsOf = (rows: MatchRowData[]) => rows.filter((r) => r.p.win).length;

function comparators(champName: ChampName): Record<SortKey, Compare> {
  return {
    new: newest,
    old: (a, b) => a.g.created - b.g.created,
    kda: (a, b) => kda(b) - kda(a),
    long: (a, b) => b.g.duration - a.g.duration,
    champion: (a, b) => champName(a.p.champ).localeCompare(champName(b.p.champ)) || newest(a, b),
    type: (a, b) => QUEUE_TYPES.indexOf(a.g.type) - QUEUE_TYPES.indexOf(b.g.type) || newest(a, b),
  };
}

function accountRows(games: CompactGame[], puuid: string | null | undefined): MatchRowData[] {
  return games.map((g) => ({ g, p: playerOf(g, puuid) })).filter((r): r is MatchRowData => !!r.p);
}

function countByType(rows: MatchRowData[]): Record<string, number> {
  const counts: Record<string, number> = {};
  for (const r of rows) counts[r.g.type] = (counts[r.g.type] || 0) + 1;
  return counts;
}

// Neighbours with the same key share a group, so `rows` must already be sorted by it.
function groupRows(rows: MatchRowData[], sort: string): MatchGroup[] {
  const groups: { key: string | null; rows: MatchRowData[] }[] = [];
  for (const r of rows) {
    const key = sort === 'type' ? r.g.type : sort === 'champion' ? r.p.champ : null;
    if (!groups.length || groups[groups.length - 1].key !== key) groups.push({ key, rows: [] });
    groups[groups.length - 1].rows.push(r);
  }
  return groups.map((group) => ({ ...group, wins: winsOf(group.rows) }));
}

export function buildMatchList(games: CompactGame[], puuid: string | null | undefined, filters: MatchFilters, champName: ChampName): MatchList {
  const rows = accountRows(games, puuid);
  const compare = comparators(champName);
  // filter() copies, so sorting never reorders the games held by the store.
  const list = rows
    .filter((r) => (filters.type === 'all' || r.g.type === filters.type) && (!filters.champ || r.p.champ === filters.champ))
    .sort(compare[filters.sort as SortKey] || compare.new);
  return { total: rows.length, counts: countByType(rows), shown: list.length, wins: winsOf(list), groups: groupRows(list, filters.sort) };
}
