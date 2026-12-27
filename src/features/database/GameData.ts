// The loaded database for the UI: champions, items, runes and summoner spells with the texts of
// one language, lookups by id, and icon URLs. The engine works on `db` (language independent).
import type { BaseAnswer, Db, DbMeta, DbTexts, Force, ProgressReading } from '../../core/data/types.ts';
import { cleanItemText } from './itemText.ts';
import { forceOf, readingsOf } from './measured.ts';
import type { UiChampion, UiItem, UiRune, UiSummoner } from './types.ts';

export class GameData {
  readonly db: Db;
  readonly meta: DbMeta | null;
  readonly champions: UiChampion[];
  readonly items: UiItem[];
  readonly trees: UiRune[];
  private readonly byId: Record<string, UiChampion>;
  private readonly itemById: Record<number, UiItem>;
  private readonly runeById: Record<number, UiRune> = {};
  private readonly summonerById: Record<number, UiSummoner>;
  private readonly iconUrl: (rel: string) => string;
  // Tells one loaded database from another, for what is worked out from it and kept.
  readonly version: number;
  // The base as Rust knows it: an answer of the engine says which one it was worked out with.
  readonly release: number;
  readonly revision: number;
  readonly finishedBoots: ReadonlySet<number>;
  readonly force: Force | null;
  // From the oldest to the newest; none in a base from before the first one.
  readonly progress: readonly ProgressReading[];

  constructor(db: Db, texts: DbTexts, iconUrl: (rel: string) => string, version = 0, base: Partial<BaseAnswer> = {}) {
    this.version = version;
    this.release = base.release ?? 0;
    this.revision = base.revision ?? 0;
    this.finishedBoots = new Set(base.finishedBoots);
    this.force = forceOf(base.force);
    this.progress = readingsOf(base.progress);
    this.db = db;
    this.meta = db.meta;
    this.iconUrl = iconUrl;
    // Texts may lack a record (a champion newer than the translation): the English name stays.
    const tx = { champions: texts.champions as Partial<DbTexts['champions']>, items: texts.items as Partial<DbTexts['items']>, runes: texts.runes as Partial<DbTexts['runes']>, summoners: texts.summoners as Partial<DbTexts['summoners']> };
    this.champions = db.champions.map((c): UiChampion => {
      const ct = tx.champions[c.id];
      return {
        ...c, name: c.id, title: '', blurb: '', allytips: [], enemytips: [], ...ct,
        passive: { name: '', description: '', ...(ct ? ct.passive : {}), icon: c.passiveIcon },
        spells: c.spells.map((s, i) => ({ name: s.key, description: '', costType: '', ...s, ...((ct && ct.spells[i]) || {}) })),
      };
    }).sort((a, b) => a.name.localeCompare(b.name));
    this.items = db.items.map((i): UiItem => {
      const item: UiItem = { ...i, name: i.nameEn, ...tx.items[i.id] };
      const effects = item.effects?.map((effect) => ({ ...effect, text: cleanItemText(effect.text) }));
      return { ...item, description: item.description && cleanItemText(item.description), effects };
    });
    this.trees = db.runes.trees.map((tree) => {
      const merged: UiRune = { ...tree, name: tx.runes[tree.id]?.name || tree.nameEn };
      merged.slots = tree.slots.map((row) => row.map((r) => {
        const rune: UiRune = { ...r, tree: tree.id, name: r.nameEn, ...tx.runes[r.id] };
        this.runeById[r.id] = rune;
        return rune;
      }));
      this.runeById[tree.id] = merged;
      return merged;
    });
    for (const s of db.runes.shards) this.runeById[s.id] = { ...s, shard: true };
    const summoners = db.summoners.map((s) => ({ ...s, name: s.nameEn, ...tx.summoners[s.id] }));
    this.byId = Object.fromEntries(this.champions.map((c) => [c.id, c]));
    this.itemById = Object.fromEntries(this.items.map((i) => [i.id, i]));
    this.summonerById = Object.fromEntries(summoners.map((s) => [s.id, s]));
  }

  champ(id: string | null | undefined): UiChampion | null { return id ? this.byId[id] || null : null; }
  item(id: number | null | undefined): UiItem | null { return id ? this.itemById[id] || null : null; }
  rune(id: number | null | undefined): UiRune | null { return id ? this.runeById[id] || null : null; }
  summoner(id: number | null | undefined): UiSummoner | null { return id ? this.summonerById[id] || null : null; }
  asset(rel: string): string { return this.iconUrl(rel); }

  // The items held that are part of a build: consumables and trinkets are not, and an id the
  // database does not know cannot be shown.
  bought(ids: number[]): number[] {
    return ids.filter((id) => { const it = this.item(id); return !!it && !['consumable', 'trinket'].includes(it.category); });
  }

  champName(id: string | null | undefined): string {
    const c = this.champ(id);
    return c ? c.name : id || '?';
  }

  // What an item does in this place among its effects, by the name the game gives it.
  effectName(item: number, place: number): string {
    const it = this.item(item);
    return it?.effects?.[place]?.name || it?.name || '?';
  }
}
