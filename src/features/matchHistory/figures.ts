// The figures the History screen and the player sheet share, so both read the same for the same
// games. Remakes count for none of them.
import { RIFT } from '../../core/matches/gameRows.ts';
import { REMAKE_SECONDS } from '../../core/matches/types.ts';
import type { MatchRowData } from './matchList.ts';

export interface Figures {
  games: number;
  wins: number;
  losses: number;
  winrate: number | null;
  // Over the totals, not the mean of each game's ratio.
  kda: number | null;
  k: number | null; d: number | null; a: number | null;
  csm: number | null;
  dpm: number | null;
  // Share of the team's kills, over the games where the whole team is known.
  kp: number | null;
}

export interface ChampionLine extends Figures { id: string }

const sum = (rows: MatchRowData[], of: (r: MatchRowData) => number) => rows.reduce((total, r) => total + of(r), 0);
const counted = (rows: MatchRowData[]) => rows.filter((r) => r.g.duration >= REMAKE_SECONDS);
const teamKills = ({ g, p }: MatchRowData) => g.players.reduce((total, x) => total + (x.team === p.team ? x.k : 0), 0);

export function figuresOf(rows: MatchRowData[]): Figures {
  const list = counted(rows);
  const games = list.length;
  const wins = list.filter((r) => r.p.win).length;
  const per = (total: number, of: number) => (of ? total / of : null);
  const [k, d, a] = [sum(list, (r) => r.p.k), sum(list, (r) => r.p.d), sum(list, (r) => r.p.a)];
  // Farm and damage are compared on Summoner's Rift; other modes only when there is nothing else.
  const rift = list.filter((r) => RIFT.includes(r.g.type));
  const farm = rift.length ? rift : list;
  const minutes = sum(farm, (r) => r.g.duration) / 60;
  const full = list.filter((r) => r.g.full);
  return {
    games, wins, losses: games - wins, winrate: per(wins, games),
    kda: games ? (k + a) / Math.max(1, d) : null,
    k: per(k, games), d: per(d, games), a: per(a, games),
    csm: per(sum(farm, (r) => r.p.cs), minutes),
    dpm: per(sum(farm, (r) => r.p.dmg), minutes),
    kp: per(sum(full, (r) => r.p.k + r.p.a), sum(full, teamKills)),
  };
}

// The latest results for the strip, the oldest first (the newest is drawn at the right).
export function recentResults(rows: MatchRowData[], limit = 20): boolean[] {
  return counted(rows).sort((a, b) => b.g.created - a.g.created).slice(0, limit).map((r) => r.p.win).reverse();
}

// One line per champion, the most played first.
export function championLines(rows: MatchRowData[]): ChampionLine[] {
  const byChampion = new Map<string, MatchRowData[]>();
  for (const r of counted(rows)) {
    if (!r.p.champ) continue;
    const list = byChampion.get(r.p.champ);
    if (list) list.push(r); else byChampion.set(r.p.champ, [r]);
  }
  return [...byChampion]
    .map(([id, list]) => ({ id, ...figuresOf(list) }))
    .sort((a, b) => b.games - a.games || b.wins - a.wins || a.id.localeCompare(b.id));
}

// The champions of the side panel: the most played, always with the one filtering the list.
export function sideChampions(lines: ChampionLine[], chosen: string | null, limit: number): ChampionLine[] {
  const top = lines.slice(0, limit);
  const picked = chosen && !top.some((c) => c.id === chosen) ? lines.find((c) => c.id === chosen) : undefined;
  return picked ? [...top.slice(0, limit - 1), picked] : top;
}
