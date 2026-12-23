// The finished match as the post-game screen draws it, from the client's game, from the app's
// record or from both; what neither knows stays null.
import { ROLES, type Role } from '../../core/data/types.ts';
import type { HistoryEntry } from '../../core/history/types.ts';
import { queueType } from '../../core/matches/compactGame.ts';
import { REMAKE_SECONDS, type CompactGame, type CompactPlayer } from '../../core/matches/types.ts';
import type { LatestMatch } from './latestMatch.ts';

export interface PostPlayer {
  key: string;
  champ: string | null;
  pos: Role | null;
  me: boolean;
  kda: { k: number; d: number; a: number } | null;
  cs: number | null;
  gold: number | null;
  // From a record, only the items of the build (no components or consumables).
  items: number[] | null;
  detail: CompactPlayer | null;
}
export interface PostObjectives { kills: number; dragons: number; barons: number; towers: number }
export interface PostTeam { ally: boolean; players: PostPlayer[]; objectives: PostObjectives | null }
export interface PostGame {
  win: boolean;
  remake: boolean;
  champ: string | null;
  pos: Role | null;
  queue: string | null;
  duration: number;
  created: number;
  me: PostPlayer | null;
  opponent: PostPlayer | null;
  // The player's team first.
  teams: [PostTeam, PostTeam];
}

const laneOrder = (p: PostPlayer) => (p.pos ? ROLES.indexOf(p.pos) : ROLES.length);
const byLane = (players: PostPlayer[]) => [...players].sort((a, b) => laneOrder(a) - laneOrder(b));
const listed = (p: CompactPlayer, me: CompactPlayer): PostPlayer => ({
  key: `p${p.pid}`, champ: p.champ, pos: p.pos, me: p.pid === me.pid,
  kda: { k: p.k, d: p.d, a: p.a }, cs: p.cs, gold: p.gold, items: p.items, detail: p,
});

function assemble(base: Omit<PostGame, 'me' | 'opponent' | 'teams' | 'remake'>, mine: PostTeam, theirs: PostTeam): PostGame {
  const me = mine.players.find((p) => p.me) ?? null;
  const opponent = me?.pos ? theirs.players.find((p) => p.pos === me.pos) ?? null : null;
  const teams: [PostTeam, PostTeam] = [{ ...mine, players: byLane(mine.players) }, { ...theirs, players: byLane(theirs.players) }];
  return { ...base, remake: base.duration < REMAKE_SECONDS, me, opponent, teams };
}

export function fromGame(game: CompactGame, me: CompactPlayer): PostGame {
  const team = (ally: boolean): PostTeam => {
    const found = game.teams.find((t) => (t.id === me.team) === ally);
    return {
      ally,
      players: game.players.filter((p) => (p.team === me.team) === ally).map((p) => listed(p, me)),
      objectives: found && game.full ? { kills: found.kills, dragons: found.dragons, barons: found.barons, towers: found.towers } : null,
    };
  };
  const base = { win: me.win, champ: me.champ, pos: me.pos, queue: game.type, duration: game.duration, created: game.created };
  return assemble(base, team(true), team(false));
}

export function fromRecord(record: HistoryEntry): PostGame {
  const unknown = { me: false, kda: null, cs: null, gold: null, items: null, detail: null };
  const mine: PostPlayer = {
    ...unknown, key: 'me', champ: record.championId || null, pos: record.role as Role | null, me: true,
    kda: { k: record.kda.kills, d: record.kda.deaths, a: record.kda.assists }, cs: record.cs, items: record.items,
  };
  const allies = record.allies.map((a, i): PostPlayer => ({ ...unknown, key: `a${i}`, champ: a.championId, pos: a.position as Role | null }));
  const enemies = record.enemies.map((e, i): PostPlayer => ({ ...unknown, key: `e${i}`, champ: e.championId, pos: e.position as Role | null, items: e.items }));
  const base = {
    win: record.win, champ: mine.champ, pos: mine.pos, queue: record.queueId === null ? null : queueType(record.queueId, ''),
    duration: record.duration, created: Date.parse(record.date),
  };
  return assemble(base, { ally: true, players: [mine, ...allies], objectives: null }, { ally: false, players: enemies, objectives: null });
}

// The client's game when it has everyone; else the record, with what the client already says
// about the player.
export function postGame({ game, player, record }: Pick<LatestMatch, 'game' | 'player' | 'record'>): PostGame | null {
  const fromClient = game && player ? fromGame(game, player) : null;
  if (fromClient && (game?.full || !record)) return fromClient;
  if (!record) return null;
  const own = fromRecord(record);
  if (!fromClient?.me) return own;
  const me = { ...fromClient.me, key: 'me', pos: fromClient.me.pos ?? own.pos };
  const [mine, theirs] = own.teams;
  const base = { win: fromClient.win, champ: fromClient.champ, pos: me.pos, queue: fromClient.queue, duration: fromClient.duration, created: fromClient.created };
  return assemble(base, { ...mine, players: mine.players.map((p) => (p.me ? me : p)) }, theirs);
}
