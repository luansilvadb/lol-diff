// The local player: their entry in the player list plus what only the active player block
// reports (gold, rune page, stats and ability levels).
import type { RawJson } from '../shared/json.ts';
import type { LivePlayer, LiveRunePage, Me } from './types.ts';

const STAT_KEYS = ['attackDamage', 'abilityPower', 'armor', 'magicResist', 'attackSpeed', 'abilityHaste', 'critChance', 'moveSpeed',
  'maxHealth', 'lifeSteal', 'omnivamp', 'physicalLethality', 'armorPenetrationPercent', 'magicPenetrationFlat', 'magicPenetrationPercent', 'attackRange', 'tenacity'];

// The local player's full rune page in the client's format (keystone first, then shards).
function runePageOf(full: RawJson): LiveRunePage | null {
  if (!full || !full.primaryRuneTree) return null;
  return {
    primaryStyleId: full.primaryRuneTree.id,
    subStyleId: full.secondaryRuneTree ? full.secondaryRuneTree.id : null,
    selectedPerkIds: [...(full.generalRunes || []), ...(full.statRunes || [])].map((r: RawJson) => r.id),
  };
}

function statsOf(raw: RawJson): Record<string, number> {
  const cs = raw || {};
  return Object.fromEntries(STAT_KEYS.filter((k) => typeof cs[k] === 'number').map((k) => [k, Math.round(cs[k] * 100) / 100]));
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
