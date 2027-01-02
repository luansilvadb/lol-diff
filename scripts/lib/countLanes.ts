// Counts from saved matches what goes into lanes.json: for each champion and lane, the items it
// starts from and what it brings. The file is kept by hand from then on, so it goes by names.
import fs from 'node:fs';
import path from 'node:path';
import zlib from 'node:zlib';

/** What the game calls things, from a built database. */
export interface Names {
  items: { id: number; nameEn: string; category: string; from: number[]; gold: { total: number } }[];
  champions: { id: string; damageType: string; spells: { key: string; maxrank: number }[] }[];
  runes: { trees: { slots: { id: number; nameEn: string }[][] }[] };
  summoners: { id: number; nameEn: string }[];
}

export interface Lane {
  matches: number;
  runes: string[];
  shards: number[];
  spells: string[];
  skills: string;
  start: string;
  boots: Record<string, number>;
  bootsAfter: number;
  first: Record<string, number>;
  later: Record<string, number>;
}

export interface Champion { damage: string; lanes: Record<string, Lane> }

const LANES = ['TOP', 'JUNGLE', 'MIDDLE', 'BOTTOM', 'SUPPORT'];
/** Finished items a champion has to have bought in a lane for the lane to count as one of its own. */
const LEAST_ITEMS = 400;
/** Players of the newest patch that are enough to go by them alone. */
const ENOUGH = 200;
/** % of the buyers below which an item is left out. */
const LEAST_SHARE = 1;
const START_SECONDS = 90;
// The support's is handed out at the start, and the game does not say to whom.
const SUPPORT_START = 3865;

class Tally {
  private counts = new Map<string, Map<string, number>>();

  add(of: string, what: string) {
    const all = this.counts.get(of) ?? new Map<string, number>();
    this.counts.set(of, all.set(what, (all.get(what) ?? 0) + 1));
  }

  /** The most common first; of equals, the first by name, so that a count comes out the same again. */
  of(of: string): [string, number][] {
    return [...(this.counts.get(of) ?? [])].sort((a, b) => b[1] - a[1] || (a[0] < b[0] ? -1 : 1));
  }

  total(of: string) {
    return this.of(of).reduce((sum, [, n]) => sum + n, 0);
  }

  top(of: string): string | undefined {
    return this.of(of)[0]?.[0];
  }
}

function* lines(folder: string): Generator<any> {
  for (const name of fs.readdirSync(folder).sort()) {
    if (!/\.jsonl(\.gz)?$/.test(name)) continue;
    const raw = fs.readFileSync(path.join(folder, name));
    const text = (name.endsWith('.gz') ? zlib.gunzipSync(raw) : raw).toString('utf8');
    for (const line of text.split('\n')) if (line.trim()) yield JSON.parse(line);
  }
}

interface Player { runes: number[]; shards?: number[]; spells: number[]; skill?: string }

/** What players bring: their whole pages, from the newest patch where it has enough of them. */
class Brought {
  readonly players = new Map<string, Player[]>();

  add(key: string, player: Player) {
    if (player.runes.length !== 6 || player.spells.length !== 2) return;
    const all = this.players.get(key) ?? [];
    this.players.set(key, all);
    all.push(player);
  }

  of(key: string) {
    return this.players.get(key) ?? [];
  }
}

const most = (players: Player[], what: (player: Player) => string) => {
  const tally = new Tally();
  for (const player of players) tally.add('', what(player));
  return tally.top('') ?? '';
};

/** A page most would recognise: each choice is the most common among those who made the ones before. */
export function commonPage(players: Player[]): number[] {
  const keystone = most(players, (p) => String(p.runes[0]));
  let left = players.filter((p) => String(p.runes[0]) === keystone);
  for (const row of [1, 2, 3]) {
    const rune = most(left, (p) => String(p.runes[row]));
    left = left.filter((p) => String(p.runes[row]) === rune);
  }
  const pair = most(left, (p) => p.runes.slice(4).sort((a, b) => a - b).join());
  return left.find((p) => p.runes.slice(4).sort((a, b) => a - b).join() === pair)?.runes ?? [];
}

/** The ability of each level, 1 to 18, as most level them and as the game allows. */
export function commonSkills(skills: string[], maxranks: number[]): string {
  const ranks = [0, 0, 0, 0];
  let out = '';
  for (let level = 1; level <= 18; level++) {
    const votes = [0, 0, 0, 0];
    for (const skill of skills) if (skill[level - 1]) votes[Number(skill[level - 1]) - 1]++;
    const allowed = [0, 1, 2, 3].filter((at) => {
      const ultimate = at === 3 && maxranks[at] === 3;
      const limit = ultimate ? Math.floor((level - 1) / 5) : Math.ceil(level / 2);
      return ranks[at] < Math.min(maxranks[at], limit);
    });
    if (!allowed.length) break;
    // Too few matches get to the last levels to ask them when the ultimate goes up.
    const ultimate = maxranks[3] === 3 && allowed.includes(3);
    const next = ultimate ? 3 : allowed.reduce((best, at) => (votes[at] > votes[best] ? at : best));
    ranks[next]++;
    out += 'QWER'[next];
  }
  return out;
}

/** `half`: only the matches whose number is even (0) or odd (1), to check the count on the others. */
export function countLanes(data: string, names: Names, half?: 0 | 1): Record<string, Champion> {
  const counted = (match: string) => half === undefined || parseInt(match.slice(-1), 16) % 2 === half;
  const items = new Map(names.items.map((item) => [item.id, item]));
  const sold = (id: number) => items.get(id)?.category === 'legendary' && items.get(id)!.gold.total >= 2000;
  const boots = (id: number) => {
    const item = items.get(id);
    if (item?.category === 'boots-upgrade') return item.from.find((part) => items.get(part)?.category === 'boots');
    return item?.category === 'boots' ? id : undefined;
  };
  const [first, later, pairs, place, starts] = [new Tally(), new Tally(), new Tally(), new Tally(), new Tally()];
  for (const d of lines(path.join(data, 'decisoes-txt'))) {
    if (d.people.length !== 10 || !sold(d.pick) || !counted(d.k)) continue;
    const [champion, lane, , , held] = d.people[d.me];
    if (d.slot > 1 || (held as number[]).some((id) => id !== d.pick && sold(id))) later.add(`${champion}|${lane}`, String(d.pick));
    else first.add(`${champion}|${lane}`, String(d.pick));
  }
  const [newest, all] = [new Brought(), new Brought()];
  for (const d of lines(path.join(data, 'fora3'))) {
    const key = `${d.champion}|${d.lane}`;
    const pair = (d.at.at(-1)?.[5] as number[] | undefined)?.map(boots).find((id) => id !== undefined);
    if (pair) pairs.add(key, String(pair));
    all.add(key, d);
  }
  for (const d of lines(path.join(data, 'api'))) {
    const keys: string[] = d.p.map((p: unknown[]) => `${p[0]}|${p[1]}`);
    const [started, finished] = [new Set<number>(), new Map<number, string[]>()];
    for (const [second, who, kind, id] of d.buy as number[][]) {
      if (kind !== 1 || who < 0) continue;
      const category = items.get(id)?.category ?? '';
      if (second < START_SECONDS && !started.has(who) && ['starter', 'jungle', 'support'].includes(category)) {
        started.add(who);
        starts.add(keys[who], String(id));
      }
      if (sold(id) || boots(id)) finished.set(who, [...(finished.get(who) ?? []), boots(id) ? 'boots' : 'item']);
    }
    for (const [who, order] of finished) if (order.includes('boots')) place.add(keys[who], String(Math.min(2, order.indexOf('boots'))));
    d.p.forEach((p: any[], who: number) => {
      const player = { runes: p[3], shards: p[4], spells: p[5], skill: d.skill[who] };
      newest.add(keys[who], player);
      all.add(keys[who], player);
    });
  }

  const name = (id: number) => items.get(id)!.nameEn;
  const runes = new Map(names.runes.trees.flatMap((tree) => tree.slots.flat()).map((rune) => [rune.id, rune.nameEn]));
  const spells = new Map(names.summoners.map((spell) => [spell.id, spell.nameEn]));
  const shares = (tally: Tally, key: string) => {
    const share = (n: number) => Math.round((1000 * n) / tally.total(key)) / 10;
    return Object.fromEntries(tally.of(key).filter(([, n]) => share(n) >= LEAST_SHARE).map(([id, n]) => [name(Number(id)), share(n)]));
  };
  const lane = (champion: Names['champions'][number], key: string): Lane => {
    const players = newest.of(key).length >= ENOUGH ? newest.of(key) : all.of(key);
    // Saved matches of before have no shards: those of the champion in any lane are close enough.
    const anywhere = LANES.flatMap((lane) => newest.of(`${champion.id}|${lane}`));
    const sharded = newest.of(key).length >= ENOUGH ? newest.of(key) : anywhere;
    const start = key.endsWith('SUPPORT') ? SUPPORT_START : Number(starts.top(key));
    return {
      matches: first.total(key),
      runes: commonPage(players).map((id) => runes.get(id) ?? String(id)),
      shards: most(sharded, (p) => p.shards!.join()).split(',').map(Number),
      spells: most(players, (p) => [...p.spells].sort((a, b) => a - b).join()).split(',').map((id) => spells.get(Number(id)) ?? id),
      skills: commonSkills(players.flatMap((p) => p.skill ?? []), champion.spells.map((spell) => spell.maxrank)),
      start: name(start),
      boots: shares(pairs, key),
      bootsAfter: Number(place.top(key) ?? 1),
      first: shares(first, key),
      later: shares(later, key),
    };
  };
  const out: Record<string, Champion> = {};
  for (const champion of [...names.champions].sort((a, b) => (a.id < b.id ? -1 : 1))) {
    const keys = LANES.map((lane) => `${champion.id}|${lane}`).filter((key) => first.total(key) + later.total(key) >= LEAST_ITEMS / (half === undefined ? 1 : 2));
    // The lane it is played in most comes first.
    keys.sort((a, b) => first.total(b) - first.total(a));
    out[champion.id] = { damage: champion.damageType, lanes: Object.fromEntries(keys.map((key) => [key.split('|')[1], lane(champion, key)])) };
  }
  return out;
}

/** A line for each lane, so that a change to one reads as such. */
export function written(champions: Record<string, Champion>, items: string[]): string {
  const lane = ([name, lane]: [string, Lane]) => `        ${JSON.stringify(name)}: ${JSON.stringify(lane)}`;
  const champion = ([id, { damage, lanes }]: [string, Champion]) =>
    `    ${JSON.stringify(id)}: {\n      "damage": ${JSON.stringify(damage)},\n      "lanes": {\n${Object.entries(lanes).map(lane).join(',\n')}\n      }\n    }`;
  return `{\n  "items": ${JSON.stringify(items)},\n  "champions": {\n${Object.entries(champions).map(champion).join(',\n')}\n  }\n}\n`;
}
