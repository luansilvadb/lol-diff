// The local player: their entry in the player list plus what only the active player block
// reports (gold, rune page, stats and ability levels).
import type { RawJson } from '../shared/json.ts';
import type { LivePlayer, LiveRunePage, Me } from './types.ts';

// The local player's full rune page in the client's format (keystone first, then shards).
function runePageOf(full: RawJson): LiveRunePage | null {
  if (!full || !full.primaryRuneTree) return null;
  return {
    primaryStyleId: full.primaryRuneTree.id,
    subStyleId: full.secondaryRuneTree ? full.secondaryRuneTree.id : null,
    selectedPerkIds: [...(full.generalRunes || []), ...(full.statRunes || [])].map((r: RawJson) => r.id),
  };
}

// Every number the game reports: the moments of a match keep them all.
function statsOf(raw: RawJson): Record<string, number> {
  const numbers = Object.entries(raw || {}).filter((entry): entry is [string, number] => typeof entry[1] === 'number');
  return Object.fromEntries(numbers.map(([name, value]) => [name, Math.round(value * 100) / 100]));
}

function abilityLevelsOf(raw: RawJson): Record<string, number> {
  const abilities = raw || {};
  return Object.fromEntries(['Q', 'W', 'E', 'R'].map((k) => [k, abilities[k] ? abilities[k].abilityLevel || 0 : 0]));
}

// active: the activePlayer block of /liveclientdata/allgamedata.
export function meOf(player: LivePlayer, active: RawJson): Me {
  return {
    ...player,
    gold: Math.floor(active.currentGold || 0),
    runes: runePageOf(active.fullRunes),
    stats: statsOf(active.championStats),
    abilities: abilityLevelsOf(active.abilities),
  };
}
