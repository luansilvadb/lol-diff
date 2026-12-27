// The player's rune page against the suggested one: which trees and runes differ and what the
// suggestion has in their place. Runes are compared across the whole page, so a player who took
// the two suggested trees the other way round keeps the runes they got right.
import type { RunePage } from '../../core/lcu/types.ts';
import type { LiveRunePage } from '../../core/live/types.ts';
import type { PageCompare, RuneSlot } from './types.ts';

// The three primary and two secondary runes of a page, each with the tree it belongs to.
const minorRunes = (page: RunePage | LiveRunePage) =>
  page.selectedPerkIds.slice(1, 6).map((id, i) => ({ id, tree: i < 3 ? page.primaryStyleId : page.subStyleId }));

// Each rune the suggestion lacks is paired with a suggested one the player lacks, of its own
// tree while there is one.
function pairRunes(rec: RunePage | LiveRunePage, cur: RunePage | LiveRunePage): RuneSlot[] {
  const missing = minorRunes(rec).filter((r) => !cur.selectedPerkIds.includes(r.id));
  const mine = minorRunes(cur).map((r) => ({ ...r, keep: rec.selectedPerkIds.slice(0, 6).includes(r.id) }));
  const paired = new Map<number, number>();
  const take = (id: number, index: number) => { if (index >= 0) paired.set(id, missing.splice(index, 1)[0].id); };
  for (const r of mine) if (!r.keep) take(r.id, missing.findIndex((m) => m.tree === r.tree));
  for (const r of mine) if (!r.keep && !paired.has(r.id)) take(r.id, missing.length ? 0 : -1);
  return mine.map(({ id }) => ({ id, suggestion: paired.get(id) ?? null }));
}

export function comparePage(rec: RunePage | LiveRunePage | null, cur: RunePage | LiveRunePage | null | undefined): PageCompare | null {
  if (!rec || !cur || !cur.selectedPerkIds.length) return null;
  const mine = cur.selectedPerkIds;
  const theirs = rec.selectedPerkIds;
  const keystone: RuneSlot = { id: mine[0], suggestion: mine[0] === theirs[0] ? null : theirs[0] };
  const runes = pairRunes(rec, cur);
  // Stat shards are one choice per row, and the same one may repeat: compared by position.
  const shards = mine.slice(6).map((id, i) => ({ id, suggestion: theirs[6 + i] === id || theirs[6 + i] === undefined ? null : theirs[6 + i] }));
  const differences = [keystone, ...runes, ...shards].filter((s) => s.suggestion !== null).length;
  // The game may leave the secondary tree out: nothing to say about it then.
  const trees = {
    primary: cur.primaryStyleId === rec.primaryStyleId ? null : rec.primaryStyleId,
    sub: cur.subStyleId === null || cur.subStyleId === rec.subStyleId ? null : rec.subStyleId,
  };
  return { keystone, runes, shards, trees, differences };
}
