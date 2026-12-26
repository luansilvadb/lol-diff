// The database on screen and what is known about it, in either window. Rust keeps it up to date;
// this follows it: the base is read again, in the language asked for, every time it changes.
import { indexDatabase } from '../../core/data/store.ts';
import { DEFAULT_LANGUAGE } from '../../core/data/locales.ts';
import type { BaseAnswer, DatabaseSituation, DbTexts } from '../../core/data/types.ts';
import type { DatabaseSource } from '../../platform/index.ts';
import { I18nService } from '../../shared/i18n/I18nService.ts';
import { Store } from '../../shared/lib/Store.ts';
import { GameData } from './GameData.ts';

export interface DatabaseState { data: GameData | null; situation: DatabaseSituation | null }

const NO_TEXTS: DbTexts = { champions: {}, items: {}, runes: {}, summoners: {} };

// Waits before each new try of a base that could not be read; after the last one, the next change
// of the database reads it again.
const RETRIES = [1_000, 4_000, 16_000];

export class DatabaseService {
  readonly store = new Store<DatabaseState>({ data: null, situation: null });
  private readonly i18n: I18nService;
  private readonly source: DatabaseSource;
  private lang = DEFAULT_LANGUAGE;
  private following: Promise<void> | null = null;
  private loading: Promise<void> = Promise.resolve();
  private request = 0;
  private shown = 0;

  constructor(i18n: I18nService, source: DatabaseSource) {
    this.i18n = i18n;
    this.source = source;
  }

  get data(): GameData | null { return this.store.get().data; }

  // Shows the database in `lang`; the first call also starts following its changes.
  async load(lang: string): Promise<void> {
    this.lang = lang;
    await (this.following ??= this.follow());
    await this.reload();
  }

  private async follow() {
    let heard = false;
    // Listening first, so that nothing changes unnoticed between asking and hearing.
    await this.source.onStatus((situation) => { heard = true; this.store.set({ situation }); });
    await this.source.onChanged(() => { void this.reload(); });
    const situation = await this.source.status();
    // An event that arrived while asking is newer than this answer.
    if (!heard) this.store.set({ situation });
  }

  // Only the answer to the latest request is shown: the language and the base may change at once.
  // Whoever waited for an older one waits for that one instead. Nobody waits for the new tries of a
  // failed one, which a newer request ends.
  private reload(request = ++this.request, tried = 0): Promise<void> {
    this.loading = this.source.load(this.lang)
      .then((answer) => (request === this.request ? this.show(answer) : this.loading))
      // What is on screen stays.
      .catch((error) => {
        console.error('[database]', error);
        if (request !== this.request || tried === RETRIES.length) return;
        setTimeout(() => { if (request === this.request) void this.reload(request, tried + 1); }, RETRIES[tried]);
      });
    return this.loading;
  }

  private show(answer: BaseAnswer | null) {
    if (!answer) { this.store.set({ data: null }); return; }
    const { dir, revision, meta } = answer;
    const db = indexDatabase({
      meta,
      champions: answer.champions ?? [],
      items: answer.items ?? [],
      runes: answer.runes ?? { trees: [], shards: [] },
      summoners: answer.summoners ?? [],
    });
    const data = new GameData(db, answer.texts ?? NO_TEXTS, (rel) => this.source.assetUrl(dir, rel, revision), ++this.shown, answer);
    this.i18n.setNames((id) => data.champName(id), (item, place) => data.effectName(item, place));
    this.store.set({ data });
  }
}
