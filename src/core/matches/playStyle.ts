// Play-style traits from Summoner's Rift games (aggressive, farmer, team player…) measured
// against typical values; tone says whether it is a strength or a habit to work on.
import { average, groupBy, round, type GameRow } from './gameRows.ts';

export interface StyleTrait {
  key: string;
  tone: 'plus' | 'minus' | 'neutral';
  value: number | string | null;
}

const trait = (key: string, tone: StyleTrait['tone'], value: StyleTrait['value']): StyleTrait => ({ key, tone, value });

function fightTrait(rift: GameRow[]): StyleTrait | null {
  const perMin = (k: 'k' | 'd') => average(rift, (r) => r[k] / (r.duration / 60)) || 0;
  const fights = perMin('k') + perMin('d');
  if (fights >= 0.42) return trait('style.aggressive', 'neutral', round(fights * 10, 1));
  if (fights <= 0.25) return trait('style.passive', 'neutral', round(fights * 10, 1));
  return null;
}

function deathTrait(rift: GameRow[]): StyleTrait | null {
  const deaths = average(rift, (r) => r.d) || 0;
  if (deaths >= 7) return trait('style.manyDeaths', 'minus', round(deaths, 1));
  if (deaths <= 4) return trait('style.safe', 'plus', round(deaths, 1));
  return null;
}

// Judged on the lane games only: jungle and support are not expected to farm like a lane.
function farmTrait(rift: GameRow[]): StyleTrait | null {
  const laners = rift.filter((r) => r.pos !== null && ['TOP', 'MIDDLE', 'BOTTOM'].includes(r.pos));
  if (laners.length < 3) return null;
  const csm = average(laners, (r) => r.csm) || 0;
  if (csm >= 7) return trait('style.farmer', 'plus', round(csm, 1));
  if (csm < 5.5) return trait('style.lowFarm', 'minus', round(csm, 1));
  return null;
}

function teamTrait(rift: GameRow[]): StyleTrait | null {
  const kp = average(rift, (r) => r.kp);
  if (kp === null) return null;
  if (kp >= 0.6) return trait('style.teamplayer', 'plus', Math.round(kp * 100));
  if (kp < 0.4) return trait('style.lonely', 'minus', Math.round(kp * 100));
  return null;
}

function carryTrait(rift: GameRow[]): StyleTrait | null {
  const share = average(rift, (r) => r.share);
  return share !== null && share >= 0.27 ? trait('style.carry', 'plus', Math.round(share * 100)) : null;
}

function visionTrait(rift: GameRow[]): StyleTrait | null {
  const vpm = average(rift, (r) => r.vpm);
  if (vpm === null) return null;
  if (vpm >= 1.1) return trait('style.vision', 'plus', round(vpm, 2));
  if (vpm < 0.5) return trait('style.lowVision', 'minus', round(vpm, 2));
  return null;
}

function championPoolTrait(rift: GameRow[]): StyleTrait | null {
  const champs = groupBy(rift, (r) => r.champ);
  if (rift.length >= 10 && champs[0] && champs[0].games / rift.length >= 0.4) return trait('style.oneTrick', 'neutral', champs[0].key);
  if (rift.length >= 15 && champs.length / rift.length >= 0.6) return trait('style.widePool', 'neutral', champs.length);
  return null;
}

export function playStyle(rows: GameRow[]): StyleTrait[] {
  const rift = rows.filter((r) => r.rift);
  if (rift.length < 5) return [];
  // In the order the traits are listed.
  const judged = [fightTrait(rift), deathTrait(rift), farmTrait(rift), teamTrait(rift), carryTrait(rift), visionTrait(rift), championPoolTrait(rift)];
  return judged.filter((t) => t !== null);
}
