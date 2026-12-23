// The post-game chart: which gold leads the match has data for, and the geometry of the filled
// area around the zero line.
import type { HistoryEntry } from '../../core/history/types.ts';
import type { CompactGame, CompactPlayer } from '../../core/matches/types.ts';

// minute, lead (above zero: the player's side is ahead).
export type LeadPoint = [number, number];
export interface DuelPoint { mine: number; theirs: number }

export interface GoldViews {
  // Item gold of the teams, from the app's record.
  items: LeadPoint[] | null;
  // Gold earned by the teams, from the client's timeline.
  team: LeadPoint[] | null;
  // The same for the player against the lane opponent, with both amounts.
  duel: { lead: LeadPoint[]; amounts: DuelPoint[]; rival: string | null } | null;
}

const MIN_POINTS = 2;
const enough = <T>(points: T[]) => (points.length >= MIN_POINTS ? points : null);

export function goldViews(game: CompactGame | null, me: CompactPlayer | null, record: HistoryEntry | null): GoldViews {
  const items = enough((record?.gold ?? []).map(([m, ally, enemy]): LeadPoint => [m, ally - enemy]));
  const gold = game?.gold;
  if (!game || !me || !gold) return { items, team: null, duel: null };
  const team = enough(gold.teams.map(([m, blue, red]): LeadPoint => [m, me.team === 100 ? blue - red : red - blue]));
  const rival = me.pos ? game.players.find((p) => p.team !== me.team && p.pos === me.pos) : undefined;
  const [mine, theirs] = [gold.players[me.pid], rival ? gold.players[rival.pid] : undefined];
  if (!rival || !mine || !theirs) return { items, team, duel: null };
  const amounts = mine.slice(0, theirs.length).map((v, i): DuelPoint => ({ mine: v, theirs: theirs[i] }));
  const lead = amounts.map((a, i): LeadPoint => [gold.teams[i]?.[0] ?? i, a.mine - a.theirs]);
  return { items, team, duel: enough(lead) ? { lead, amounts, rival: rival.champ } : null };
}

// How far the largest lead of a side reaches from the zero line to the edge.
const REACH = 0.9;

// The largest lead of the player's side and of the enemies'.
const leads = (points: LeadPoint[]) => [Math.max(0, ...points.map(([, v]) => v)), Math.max(0, ...points.map(([, v]) => -v))];

// Where the zero line sits, from the top (0) to the bottom (1): each side has the room its largest
// lead needs, so a match only one side led fills the chart.
export function zeroLine(points: LeadPoint[]): number {
  const [up, down] = leads(points);
  return up + down ? up / (up + down) : 0.5;
}

const span = (points: LeadPoint[]) => [points[0][0], Math.max(points[points.length - 1][0], points[0][0] + 1)];

// Where a point sits across the chart, from 0 to 1.
export function across(points: LeadPoint[], index: number): number {
  const [from, to] = span(points);
  return (points[index][0] - from) / (to - from);
}

// The area between the lead line and zero, for a viewBox of width × height.
export function areaPath(points: LeadPoint[], width: number, height: number): string {
  const zero = zeroLine(points) * height;
  const [up, down] = leads(points);
  const scale = (height * REACH) / Math.max(1, up + down);
  const line = points.map(([, v], i) => `${(across(points, i) * width).toFixed(1)} ${(zero - v * scale).toFixed(1)}`);
  return `M0 ${zero} L${line.join(' L')} L${width} ${zero}z`;
}

export function nearestIndex(points: LeadPoint[], fraction: number): number {
  return points.reduce((best, _, i) => (Math.abs(across(points, i) - fraction) < Math.abs(across(points, best) - fraction) ? i : best), 0);
}
