// The recommendation engine (Rust) in the app's context: each screen's question with the player's
// champion pool, counter lists, mastery, history and, with the client connected, its rune pages.
// An answer from another database than the one on screen is refused. What to buy takes a second or
// two to work out: a screen gets what is there at once, then the items, then why each of them.
import type {
  Answered, Asker, ChampionAnswer, ChampionRequest, DraftBoard, DraftFocus, DraftRequest, LoadingAnswer, LoadingRequest,
  MatchAnswer, MatchRequest, Progress, WantedPages, Worked,
} from '../../core/recommendation/generatedTypes.ts';
import { isSuperseded, type EngineSource } from '../../platform/index.ts';
import type { ClientService } from '../client/index.ts';
import type { DatabaseService } from '../database/index.ts';
import type { MatchHistoryService } from '../matchHistory/index.ts';
import type { SettingsService } from '../settings/index.ts';
import { Answers, type Unread } from './Answers.ts';
import { ClientPages, type ReadPages } from './ClientPages.ts';
import { SentHistory } from './SentHistory.ts';
import { StaleBase } from './StaleBase.ts';

export type DraftInput = Pick<DraftRequest, 'live' | 'allies' | 'enemies' | 'bans' | 'myRole' | 'marked'>;
export type ChampionInput = Pick<ChampionRequest, 'championId' | 'enemyId' | 'enemyIds' | 'role'>;
export type MatchInput = Pick<MatchRequest, 'me' | 'allies' | 'enemies' | 'buildGold' | 'minute' | 'towersDown'>;

// The client usually answers within this, and then the first build drawn already has its page:
// drawing its own runes before would swap them right under the player's eyes.
export const PATIENCE = 150;
// A match on screen keeps its recommendation this long before the state of the match moves under it:
// most of the time the new one is there by then, and nothing changes twice.
export const HOLD = 250;

interface Staged { wantedPages: WantedPages | null; items: Worked }
type Show<T> = (partial: T & Unread) => void;

export class EngineService {
  // What the screens were last shown, for one mounted again with nothing changed.
  readonly views = new Answers();
  private readonly answers = new Answers();
  private readonly pages: ClientPages;
  private readonly sent: SentHistory;
  private readonly histories = new WeakMap<object, number>();
  private counted = 0;
  // Told what a screen was answered about the running match, so it can be recorded with no second
  // question (wired in app/services.ts).
  onMatch: (input: MatchInput, answer: MatchAnswer, pages: MatchRequest['pages']) => void = () => {};

  constructor(
    private readonly source: EngineSource,
    private readonly database: DatabaseService,
    private readonly settings: SettingsService,
    private readonly client: ClientService,
    private readonly history: MatchHistoryService,
  ) {
    this.pages = new ClientPages(client);
    this.sent = new SentHistory(source, history);
  }

  // The saved matches, which say what to pick: a number for them, too long to compare at every
  // render. Items do not depend on them.
  private learned(): number {
    const learned = this.history.learnFrom();
    if (!this.histories.has(learned)) this.histories.set(learned, ++this.counted);
    return this.histories.get(learned) ?? 0;
  }

  // What a screen's answer depends on beyond what the screen asks about.
  depends(): string {
    return JSON.stringify([this.database.data?.version ?? 0, this.learned(), this.context(), this.client.connected]);
  }

  private ask<T>(kind: string, shown: object, run: () => Promise<Answered<T>>): Promise<T> {
    const data = this.database.data;
    return this.answers.ask(this.key(kind, shown), async () => {
      const { release, revision, answer } = await run();
      if (release !== data?.release || revision !== data.revision) throw new StaleBase();
      return answer;
    });
  }

  private key(kind: string, shown: object): string {
    return `${kind} ${this.database.data?.version ?? 0} ${JSON.stringify(shown)}`;
  }

  // The same for an answer with items. Only a finished one is kept; the others are not shared
  // either: Rust ends the wait of an older question, and who asked that again would end with it.
  private async askItems<T extends Staged>(kind: string, shown: object, run: () => Promise<Answered<T>>): Promise<T> {
    const key = this.key(kind, shown);
    const data = this.database.data;
    const known = this.answers.peek<T>(key);
    if (known) return known;
    const { release, revision, answer } = await run().catch((error) => { throw isSuperseded(error) ? new StaleBase() : error; });
    if (release !== data?.release || revision !== data.revision) throw new StaleBase();
    if (answer.items.progress === 'whole') this.answers.keep(key, answer);
    return answer;
  }

  private context() {
    const s = this.settings.value;
    return { pool: s.pool, overrides: s.counterOverrides, mastery: this.client.mastery, pickableIds: this.client.pickable };
  }

  draftBoard(input: DraftInput): Promise<DraftBoard> {
    const request = { ...input, ...this.context() };
    return this.ask('draft', { request, learned: this.learned() }, () => this.sent.with((history) => this.source.draft({ ...request, history })));
  }

  draftFocus(
    input: DraftInput, focus: string | null, mine: string | null, by: Asker, show: Show<DraftFocus>,
  ): Promise<DraftFocus & Unread> {
    const draft = { ...input, ...this.context() };
    return this.staged(focus, (pages, items) => this.askItems('focus', { draft, focus, mine, pages, learned: this.learned() }, () => this.sent.with(
      (history) => this.source.focus({ draft: { ...draft, history }, focus, mine, pages }, items, by))), show);
  }

  champion(input: ChampionInput, show: Show<ChampionAnswer>): Promise<ChampionAnswer & Unread> {
    const overrides = this.settings.value.counterOverrides;
    return this.staged(input.championId, (pages, items) => this.askItems('champion', { ...input, overrides, pages },
      () => this.source.champion({ ...input, overrides, pages }, items)), show);
  }

  // `drawn`: the match is on screen already, and may wait a little for its next recommendation.
  async match(input: MatchInput, show: Show<MatchAnswer>, drawn: boolean): Promise<MatchAnswer & Unread> {
    let sent: ReadPages = null;
    let told = false;
    // Recorded once, as soon as the items are worked out: why each of them comes later.
    const tell = (answer: MatchAnswer) => {
      if (told || answer.items.progress === 'quick') return;
      told = true;
      this.onMatch(input, answer, sent);
    };
    const answer = await this.staged(input.me.championId, (pages, items) => {
      sent = pages;
      return this.askItems('match', { ...input, pages }, () => this.source.match({ ...input, pages }, items));
    }, (partial) => { tell(partial); show(partial); }, drawn ? HOLD : 0);
    tell(answer);
    return answer;
  }

  loading(request: LoadingRequest): Promise<LoadingAnswer> {
    return this.ask('loading', request, () => this.source.loading(request));
  }

  // What is there at once is shown, after `hold` at most; then each step as it comes.
  private async staged<T extends Staged>(
    championId: string | null, ask: (pages: ReadPages, items: Progress) => Promise<T>, show: Show<T>, hold = 0,
  ): Promise<T & Unread> {
    const { answer: first, pages, failed } = await this.withPages(championId, (read) => ask(read, 'quick'), show);
    const said = (answer: T): T & Unread => (failed ? { ...answer, pagesUnread: true } : answer);
    if (first.items.progress === 'whole') return said(first);
    if (first.items.progress === 'items' || !hold) show(said(first));
    if (first.items.progress === 'quick') {
      const slow = hold ? setTimeout(() => show(said(first)), hold) : undefined;
      const items = await ask(pages, 'items').finally(() => clearTimeout(slow));
      if (items.items.progress === 'whole') return said(items);
      show(said(items));
    }
    return said(await ask(pages, 'whole'));
  }

  // The engine asks for the pages of the role it built for when they were not sent: they are read
  // and the question asked again. A client slow with them does not hold the build back: past
  // PATIENCE, `show` gets the first answer, whose build has its own runes.
  private async withPages<T extends Staged>(championId: string | null, ask: (pages: ReadPages) => Promise<T>, show: Show<T>) {
    const key = this.database.data?.champ(championId)?.key ?? 0;
    const known = this.pages.of(key);
    const first = await ask(known);
    if (!first.wantedPages) return { answer: first, pages: known, failed: false };
    const slow = setTimeout(() => show(first), PATIENCE);
    const { pages, failed } = await this.pages.read(first.wantedPages);
    clearTimeout(slow);
    return { answer: await ask(pages), pages, failed };
  }
}
