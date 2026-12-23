// In-game data from the Live Client Data API, served by the game itself while a match runs,
// as a compact snapshot: my champion, gold, level, stats, items, both teams with real
// positions, the objectives each team took and a kill feed. The roster from the LCU (roles
// picked in draft, ranks, puuids) fills in what the game does not report.
import type { Db } from '../data/types.ts';
import type { RosterEntry } from '../lcu/types.ts';
import type { RawJson } from '../shared/json.ts';
import { eventListOf, readEvents, type TeamEvents } from './events.ts';
import { meOf } from './meOf.ts';
import { playerOf } from './playerOf.ts';
import type { LiveGame, LivePlayer, Side } from './types.ts';

function matchStateOf(data: RawJson): Pick<LiveGame, 'result' | 'gameTime' | 'gameMode'> {
  const end = eventListOf(data).find((e: RawJson) => e.EventName === 'GameEnd');
  return {
    result: end ? end.Result : null,
    gameTime: data.gameData ? data.gameData.gameTime : 0,
    gameMode: data.gameData ? data.gameData.gameMode : null,
  };
}

// The objectives and the feed with ORDER / CHAOS turned into ally / enemy.
function seenFrom(myTeam: string, events: TeamEvents): Pick<LiveGame, 'objectives' | 'feed'> {
  const enemyTeam = myTeam === 'ORDER' ? 'CHAOS' : 'ORDER';
  const side = (team: string | null): Side | null => (team === myTeam ? 'ally' : team === enemyTeam ? 'enemy' : null);
  return {
    objectives: { ally: events[myTeam === 'ORDER' ? 'ORDER' : 'CHAOS'], enemy: events[enemyTeam] },
    feed: events.feed.map((e) => ({ ...e, team: side(e.team) })),
  };
}

// data: /liveclientdata/allgamedata.
export function normalize(data: RawJson, db: Db, roster: RosterEntry[] | null = null): LiveGame {
  const meName = data.activePlayer.riotId || data.activePlayer.summonerName;
  const players = (data.allPlayers || []).map((p: RawJson) => playerOf(p, db, roster)) as LivePlayer[];
  const me = players.find((p) => p.name === meName) || null;
  return {
    ...matchStateOf(data),
    me: me && meOf(me, data.activePlayer),
    allies: me ? players.filter((p) => p.team === me.team) : [],
    enemies: me ? players.filter((p) => p.team !== me.team) : players,
    ...seenFrom(me ? me.team : 'ORDER', readEvents(data, players)),
  };
}
