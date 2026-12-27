// The scoreboard's words: the objectives each team took, and the champion's name.
import type { Objectives } from '../../core/live/types.ts';

export type ObjectiveKey = 'dragons' | 'grubs' | 'heralds' | 'barons' | 'atakhan' | 'towers' | 'inhibs';
const ORDER: ObjectiveKey[] = ['dragons', 'grubs', 'heralds', 'barons', 'atakhan', 'towers', 'inhibs'];

export const objectiveCounts = (o: Objectives): { key: ObjectiveKey; n: number }[] =>
  ORDER.map((key) => ({ key, n: key === 'dragons' ? o.dragons.length : o[key] })).filter((x) => x.n > 0);

// The champion's name is set large; longer names step down so the scoreboard keeps its place.
export const titleSize = (name: string): '' | 'long' | 'xlong' => (name.length > 11 ? 'xlong' : name.length > 7 ? 'long' : '');

// From the size a long name falls back to (`floor`, at which it is `width` wide) up to `max`,
// as far as the room beside the score allows. Never below the floor.
export const fittedSize = (floor: number, max: number, width: number, room: number) =>
  (width > 0 ? Math.max(floor, Math.min(max, Math.floor((floor * room) / width))) : floor);
