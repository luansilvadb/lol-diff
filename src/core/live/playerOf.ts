// One player of the in-game list. The roster from the LCU (roles picked in draft, ranks,
// puuids) fills in what the game does not report.
import type { Db, Role } from '../data/types.ts';
import type { RosterEntry } from '../lcu/types.ts';
import type { RawJson } from '../shared/json.ts';
import type { LivePlayer, Scores } from './types.ts';

const POSITION: Record<string, Role> = { TOP: 'TOP', JUNGLE: 'JUNGLE', MIDDLE: 'MIDDLE', BOTTOM: 'BOTTOM', UTILITY: 'SUPPORT' };

function championIdOf(player: RawJson, db: Db): string | null {
  const raw: string = (player.rawChampionName || '').replace('game_character_displayname_', '');
  if (db.byId[raw]) return raw;
  const name: string = (player.championName || '').toLowerCase();
  const found = db.champions.find((c) => c.id.toLowerCase() === name.replace(/[^a-z]/g, ''));
  return found ? found.id : raw || null;
}

// Summoner spell id from "GeneratedTip_SummonerSpell_SummonerFlash_DisplayName" (longest
// matching spell key, so variants like SummonerSmite… still resolve), else by English name.
function spellIdOf(spell: RawJson, db: Db): number | null {
  if (!spell) return null;
  const raw: string = spell.rawDisplayName || '';
  const list = db.summoners || [];
  const byKey = list.filter((s) => raw.includes(s.key)).sort((a, b) => b.key.length - a.key.length)[0];
  const found = byKey || list.find((s) => s.nameEn === spell.displayName);
  return found ? found.id : null;
}

function spellsOf(player: RawJson, db: Db): (number | null)[] {
  const spells = player.summonerSpells;
  return spells ? [spellIdOf(spells.summonerSpellOne, db), spellIdOf(spells.summonerSpellTwo, db)] : [];
}

const rosterEntryOf = (player: RawJson, championId: string | null, roster: RosterEntry[] | null) =>
  (roster || []).find((r) => r.championId === championId && r.team === player.team);

const positionOf = (player: RawJson, entry: RosterEntry | undefined): Role | null =>
  POSITION[player.position] || (entry ? entry.position : null) || null;

const keystoneOf = (player: RawJson): number | null => (player.runes && player.runes.keystone ? player.runes.keystone.id : null);

const itemGold = (db: Db, items: number[]) => items.reduce((s, id) => s + (db.itemById[id] ? db.itemById[id].gold.total : 0), 0);

// The API can leave the scores out, whole or in part: filled here so no view has to.
function scoresOf(raw: RawJson): Scores {
  const s = raw || {};
  return { kills: s.kills || 0, deaths: s.deaths || 0, assists: s.assists || 0, creepScore: s.creepScore || 0, wardScore: s.wardScore || 0 };
}

export function playerOf(p: RawJson, db: Db, roster: RosterEntry[] | null): LivePlayer {
  const championId = championIdOf(p, db);
  const extra = rosterEntryOf(p, championId, roster);
  const items: number[] = (p.items || []).map((i: RawJson) => i.itemID);
  return {
    championId,
    name: p.riotId || p.summonerName,
    puuid: extra ? extra.puuid : null,
    team: p.team,
    position: positionOf(p, extra),
    rank: extra ? extra.rank : null,
    level: p.level,
    dead: !!p.isDead,
    respawn: p.isDead ? Math.ceil(p.respawnTimer || 0) : 0,
    spells: spellsOf(p, db),
    keystone: keystoneOf(p),
    items,
    itemGold: itemGold(db, items),
    scores: scoresOf(p.scores),
  };
}
