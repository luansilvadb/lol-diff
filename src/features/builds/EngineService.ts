// The recommendation engine (Rust) in the app's context: each screen's question with the player's
// champion pool, counter lists, mastery, history and, with the client connected, its rune pages.
// An answer from another database than the one on screen is refused.
import type {
  Answered, ChampionAnswer, ChampionRequest, DraftBoard, DraftFocus, DraftRequest, LoadingAnswer, LoadingRequest,
  MatchAnswer, MatchRequest, WantedPages,
} from '../../core/recommendation/generatedTypes.ts';
import type { EngineSource } from '../../platform/index.ts';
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
export type MatchInput = Pick<MatchRequest, 'me' | 'allies' | 'enemies' | 'buildGold'>;

// The client usually answers within this, and then the first build drawn already has its page:
// drawing its own runes before would swap them right under the player's eyes.
export const PATIENCE = 150;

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

  // The database and the history of an answer; the history is too long to compare at every render.
  private stamp(): string {
    const learned = this.history.learnFrom();
    if (!this.histories.has(learned)) this.histories.set(learned, ++this.counted);
    return `${this.database.data?.version ?? 0}.${this.histories.get(learned)}`;
  }

  // What a screen's answer depends on beyond what the screen asks about.
  depends(): string {
    return JSON.stringify([this.stamp(), this.context(), this.client.connected]);
  }

  private ask<T>(kind: string, shown: object, run: () => Promise<Answered<T>>): Promise<T> {
    const data = this.database.data;
    return this.answers.ask(`${kind} ${this.stamp()} ${JSON.stringify(shown)}`, async () => {
      const { release, revision, answer } = await run();
      if (release !== data?.release || revision !== data.revision) throw new StaleBase();
      return answer;
    });
  }

  private context() {
    const s = this.settings.value;
    return { pool: s.pool, overrides: s.counterOverrides, mastery: this.client.mastery, pickableIds: this.client.pickable };
  }

  draftBoard(input: DraftInput): Promise<DraftBoard> {
    const request = { ...input, ...this.context() };
    return this.ask('draft', request, () => this.sent.with((history) => this.source.draft({ ...request, history })));
  }

  draftFocus(
    input: DraftInput, focus: string | null, mine: string | null, partial: (answer: DraftFocus) => void,
  ): Promise<DraftFocus & Unread> {
    const draft = { ...input, ...this.context() };
    return this.withPages(focus, (pages) => this.ask('focus', { draft, focus, mine, pages }, () => this.sent.with(
      (history) => this.source.focus({ draft: { ...draft, history }, focus, mine, pages }))), partial);
  }

  champion(input: ChampionInput, partial: (answer: ChampionAnswer) => void): Promise<ChampionAnswer & Unread> {
    const overrides = this.settings.value.counterOverrides;
    return this.withPages(input.championId, (pages) => this.ask('champion', { ...input, overrides, pages }, () => this.sent.with(
      (history) => this.source.champion({ ...input, overrides, pages, history }))), partial);
  }

  match(input: MatchInput): Promise<MatchAnswer & Unread> {
    let sent: ReadPages = null;
    const answer = this.withPages(input.me.championId, (pages) => {
      sent = pages;
      return this.ask('match', { ...input, pages }, () => this.sent.with((history) => this.source.match({ ...input, pages, history })));
    });
    // A failure is for whoever asked to handle.
    void answer.then((told) => this.onMatch(input, told, sent), () => {});
    return answer;
  }

  loading(request: LoadingRequest): Promise<LoadingAnswer> {
    return this.ask('loading', request, () => this.source.loading(request));
  }

  // The engine asks for the pages of the role it built for when they were not sent: they are read
  // and the question asked again. A client slow with them does not hold the build back: past
  // PATIENCE, `partial` gets the first answer, whose build has its own runes.
  private async withPages<T extends { wantedPages: WantedPages | null }>(
    championId: string | null, ask: (pages: ReadPages) => Promise<T>, partial?: (answer: T) => void,
  ): Promise<T & Unread> {
    const key = this.database.data?.champ(championId)?.key ?? 0;
    const first = await ask(this.pages.of(key));
    if (!first.wantedPages) return first;
    const slow = partial && setTimeout(() => partial(first), PATIENCE);
    const { pages, failed } = await this.pages.read(first.wantedPages);
    clearTimeout(slow);
    const answer = await ask(pages);
    return failed ? { ...answer, pagesUnread: true } : answer;
  }
}
