// The recommendation engine (Rust) in the app's context: each screen's question with the player's
// champion pool, mastery and history. An answer from another database than the one on screen is
// refused. What to bring and what to buy take a second or two each to work out: a screen is told how
// far it got at once, then with the runes, then with the items, then with why each of them.
import type {
  Answered, Asker, ChampionAnswer, ChampionRequest, DraftBoard, DraftFocus, DraftRequest, LoadingAnswer, LoadingRequest,
  MatchAnswer, MatchRequest, Progress, WhyCard, WhyRequest, Worked,
} from '../../core/recommendation/generatedTypes.ts';
import { isSuperseded, type EngineSource } from '../../platform/index.ts';
import type { ClientService } from '../client/index.ts';
import type { DatabaseService } from '../database/index.ts';
import type { MatchHistoryService } from '../matchHistory/index.ts';
import type { SettingsService } from '../settings/index.ts';
import { Answers } from './Answers.ts';
import type { Publish } from './question.ts';
import { SentHistory } from './SentHistory.ts';
import { StaleBase } from './StaleBase.ts';
import { reached } from './tuning.ts';

export type DraftInput = Pick<DraftRequest, 'live' | 'allies' | 'enemies' | 'bans' | 'myRole' | 'marked'>;
export type ChampionInput = Pick<ChampionRequest, 'championId' | 'enemyId' | 'enemyIds' | 'role'>;
export type MatchInput = Pick<MatchRequest, 'me' | 'allies' | 'enemies' | 'buildGold' | 'minute' | 'towersDown'>;

// What to ask for next, once this much is there.
const NEXT: Record<Progress, Progress> = { quick: 'runes', runes: 'items', items: 'whole', whole: 'whole' };

interface Staged { items: Worked }

const ended = ({ items }: Staged) => items.failed || items.progress === 'whole';

export class EngineService {
  // What the screens were last shown, for one mounted again with nothing changed.
  readonly views = new Answers();
  private readonly answers = new Answers();
  private readonly sent: SentHistory;
  private readonly histories = new WeakMap<object, number>();
  private counted = 0;
  // Told what a screen was answered about the running match, so it can be recorded with no second
  // question (wired in app/services.ts).
  onMatch: (input: MatchInput, answer: MatchAnswer) => void = () => {};

  constructor(
    private readonly source: EngineSource,
    private readonly database: DatabaseService,
    private readonly settings: SettingsService,
    private readonly client: ClientService,
    private readonly history: MatchHistoryService,
  ) {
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

  // The same for an answer with items. Only a finished one is kept, and one that failed is asked
  // again; the others are not shared either: Rust ends the wait of an older question, and who asked
  // that again would end with it.
  private async askItems<T extends Staged>(kind: string, shown: object, run: () => Promise<Answered<T>>): Promise<T> {
    const key = this.key(kind, shown);
    const data = this.database.data;
    const known = this.answers.peek<T>(key);
    if (known) return known;
    const { release, revision, answer } = await run().catch((error) => { throw isSuperseded(error) ? new StaleBase() : error; });
    if (release !== data?.release || revision !== data.revision) throw new StaleBase();
    if (reached(answer.items, 'whole')) this.answers.keep(key, answer);
    return answer;
  }

  private context() {
    return { pool: this.settings.value.pool, mastery: this.client.mastery, pickableIds: this.client.pickable };
  }

  draftBoard(input: DraftInput): Promise<DraftBoard> {
    const request = { ...input, ...this.context() };
    return this.ask('draft', { request, learned: this.learned() }, () => this.sent.with((history) => this.source.draft({ ...request, history })));
  }

  draftFocus(input: DraftInput, focus: string | null, by: Asker, show: Publish<DraftFocus>): Promise<DraftFocus> {
    const draft = { ...input, ...this.context() };
    return this.staged((items) => this.askItems('focus', { draft, focus, learned: this.learned() }, () => this.sent.with(
      (history) => this.source.focus({ draft: { ...draft, history }, focus }, items, by))), show);
  }

  champion(input: ChampionInput, show: Publish<ChampionAnswer>): Promise<ChampionAnswer> {
    return this.staged((items) => this.askItems('champion', input, () => this.source.champion(input, items)), show);
  }

  async match(input: MatchInput, show: Publish<MatchAnswer>): Promise<MatchAnswer> {
    let told = false;
    // Recorded once, as soon as the items are worked out: why each of them comes later.
    const tell = (answer: MatchAnswer) => {
      if (told || !reached(answer.items, 'items')) return;
      told = true;
      this.onMatch(input, answer);
    };
    const ask = (items: Progress) => this.askItems('match', input, () => this.source.match(input, items));
    const answer = await this.staged(ask, (partial) => { tell(partial); show(partial); });
    tell(answer);
    return answer;
  }

  loading(request: LoadingRequest): Promise<LoadingAnswer> {
    return this.ask('loading', request, () => this.source.loading(request));
  }

  // What weighed in an item or in a build: `show` gets what is known of it already, which may be
  // nothing but who and what there is to weigh.
  async why(request: WhyRequest, show: Publish<WhyCard>): Promise<WhyCard> {
    const known = this.answers.peek<WhyCard>(this.key('why', request));
    if (known) return known;
    show((await this.source.why(request, false)).answer);
    return this.ask('why', request, () => this.source.why(request, true));
  }

  // Each step is told as it comes. Rust says how far an answer goes: in a match nobody chooses runes
  // any more, and that step is not there. A screen that was left asks for no more: whoever is looking
  // now waits for the same turn.
  private async staged<T extends Staged>(ask: (items: Progress) => Promise<T>, show: Publish<T>): Promise<T> {
    let answer = await ask('quick');
    while (!ended(answer)) {
      if (show(answer) === false) throw new StaleBase();
      answer = await ask(NEXT[answer.items.progress]);
    }
    return answer;
  }
}
