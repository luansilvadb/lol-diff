// What the player sheet shows of a player's recent games. The account's own sheet uses the same
// games as History, so their figures match.
import { analyzeGames, type Analysis } from '../../core/matches/analyzeGames.ts';
import type { CompactGame } from '../../core/matches/types.ts';
import { championLines, figuresOf, recentResults, type ChampionLine, type Figures } from './figures.ts';
import { accountRows, type MatchRowData } from './matchList.ts';

export interface SheetStats {
  figures: Figures;
  results: MatchRowData[];
  streak: Analysis['streak'];
  onChampion: ChampionLine | null;
  champions: ChampionLine[];
  roles: Analysis['byRole'];
  traits: Analysis['traits'];
  last: MatchRowData[];
}

const CHAMPIONS = 5;
const LAST = 10;

// games: newest first, as they are stored and fetched.
export function sheetStats(games: CompactGame[], puuid: string, championId: string | null): SheetStats {
  const rows = accountRows(games, puuid);
  const lines = championLines(rows);
  const analysis = analyzeGames(games, puuid);
  return {
    figures: figuresOf(rows),
    results: recentResults(rows),
    streak: analysis.streak,
    onChampion: lines.find((c) => c.id === championId) ?? null,
    champions: lines.slice(0, CHAMPIONS),
    roles: analysis.byRole,
    traits: analysis.traits,
    last: [...rows].sort((a, b) => b.g.created - a.g.created).slice(0, LAST),
  };
}
