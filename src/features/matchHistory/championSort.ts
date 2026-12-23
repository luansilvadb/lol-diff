// The columns of the champions table and the order a click on one gives.
import type { ChampionLine } from './figures.ts';

export const CHAMPION_COLUMNS = ['champion', 'games', 'winrate', 'kda', 'csm', 'dpm', 'kp'] as const;
export type ChampionColumn = (typeof CHAMPION_COLUMNS)[number];
export interface ChampionSort { column: ChampionColumn; descending: boolean }

export const DEFAULT_SORT: ChampionSort = { column: 'games', descending: true };

// The same column flips; a new one starts from the best, names from A.
export function nextSort(current: ChampionSort, column: ChampionColumn): ChampionSort {
  return { column, descending: current.column === column ? !current.descending : column !== 'champion' };
}

export function sortChampions(lines: ChampionLine[], { column, descending }: ChampionSort, nameOf: (id: string) => string): ChampionLine[] {
  const sign = descending ? -1 : 1;
  const byName = (a: ChampionLine, b: ChampionLine) => nameOf(a.id).localeCompare(nameOf(b.id));
  return [...lines].sort((a, b) => {
    if (column === 'champion') return sign * byName(a, b);
    const [x, y] = [a[column], b[column]];
    // Unknown figures stay at the end in both directions; equal ones by games, then name.
    if (x === null || y === null) return x === y ? byName(a, b) : x === null ? 1 : -1;
    return sign * (x - y) || b.games - a.games || byName(a, b);
  });
}
