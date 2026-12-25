// What the Library lists: champions and items under their filters, and the pool cards.
import type { LearningEntry } from '../../core/history/types.ts';
import { recordFor } from './record.ts';
import { matches } from './search.ts';

export interface ChampionFilter { query: string; role: string | null; tag: string | null }
export interface ItemFilter { query: string; category: string | null; stat: string | null }

export const CHAMPION_TAGS = ['Fighter', 'Tank', 'Mage', 'Assassin', 'Marksman', 'Support'];
export const ITEM_STATS = ['ad', 'ap', 'as', 'crit', 'armor', 'mr', 'hp', 'haste', 'lethality', 'armorPen', 'magicPen', 'lifesteal', 'omnivamp', 'mana', 'hsp', 'msPct'];
const CATEGORIES = ['legendary', 'epic', 'boots', 'boots-upgrade', 'component', 'starter', 'support', 'jungle', 'consumable', 'trinket', 'other'];
// Categories that hold at most a stray item: offered only when the database has one.
const RARE = ['epic', 'other'];

interface Champion { id: string; name: string; positions: string[]; tags: string[] }
interface Item { name: string; nameEn: string; category: string; features: { stats: Record<string, number> } }

export const isFiltered = (f: ChampionFilter) => !!(f.query.trim() || f.role || f.tag);

export function filterChampions<T extends Champion>(list: T[], f: ChampionFilter): T[] {
  return list.filter((c) => (!f.role || c.positions.includes(f.role)) && (!f.tag || c.tags.includes(f.tag)) && matches(f.query, c.name, c.id));
}

const hasStat = (item: Item, stat: string) => !!item.features.stats[stat] || (stat === 'magicPen' && !!item.features.stats.magicPenFlat);

export function filterItems<T extends Item>(list: T[], f: ItemFilter, locale: string): T[] {
  return list
    .filter((i) => (!f.category || i.category === f.category) && (!f.stat || hasStat(i, f.stat)) && matches(f.query, i.name, i.nameEn))
    .sort((a, b) => a.name.localeCompare(b.name, locale));
}

export const itemCategories = (list: Item[]) => CATEGORIES.filter((c) => !RARE.includes(c) || list.some((i) => i.category === c));

export interface PoolCard { id: string; games: number; wins: number }

// The pool champions shown as cards: the most played first, then the order of the pool.
export function poolCards(pool: Record<string, string[]>, entries: LearningEntry[], limit = 4): PoolCard[] {
  const ids = [...new Set(Object.values(pool).flat())];
  return ids
    .map((id) => {
      const { games, wins } = recordFor(entries, id);
      return { id, games, wins };
    })
    .sort((a, b) => b.games - a.games)
    .slice(0, limit);
}
