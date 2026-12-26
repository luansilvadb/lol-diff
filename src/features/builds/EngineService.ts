// The recommendation engine (Rust) in the app's context: each screen's question with the player's
// champion pool, counter lists, mastery and history. An answer from another database than the one on
// screen is refused. What to bring and what to buy take a second or two each to work out: a screen
// gets what is there at once, then the runes, then the items, then why each of them.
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

export type DraftInput = Pick<DraftRequest, 'live' | 'allies' | 'enemies' | 'bans' | 'myRole' | 'marked'>;
export type ChampionInput = Pick<ChampionRequest, 'championId' | 'enemyId' | 'enemyIds' | 'role'>;
export type MatchInput = Pick<MatchRequest, 'me' | 'allies' | 'enemies' | 'buildGold' | 'minute' | 'towersDown'>;

// A match on screen keeps its recommendation this long before the state of the match moves under it:
// most of the time the new one is there by then, and nothing changes twice.
export const HOLD = 250;

// What to ask for next, once this much is there.
const NEXT: Record<Progress, Progress> = { quick: 'runes', runes: 'items', items: 'whole', whole: 'whole' };

interface Staged { items: Worked }

const bought = ({ items }: Staged) => items.progress === 'items' || items.progress === 'whole';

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

  draftFocus(input: DraftInput, focus: string | null, mine: string | null, by: Asker, show: Publish<DraftFocus>): Promise<DraftFocus> {
    const draft = { ...input, ...this.context() };
    return this.staged((items) => this.askItems('focus', { draft, focus, mine, learned: this.learned() }, () => this.sent.with(
      (history) => this.source.focus({ draft: { ...draft, history }, focus, mine, pages: null }, items, by))), show);
  }

  champion(input: ChampionInput, show: Publish<ChampionAnswer>): Promise<ChampionAnswer> {
    const request = { ...input, overrides: this.settings.value.counterOverrides };
    return this.staged((items) => this.askItems('champion', request, () => this.source.champion(request, items)), show);
  }

  // `drawn`: the match is on screen already, and may wait a little for its next recommendation.
  async match(input: MatchInput, show: Publish<MatchAnswer>, drawn: boolean): Promise<MatchAnswer> {
    let told = false;
    // Recorded once, as soon as the items are worked out: why each of them comes later.
    const tell = (answer: MatchAnswer) => {
      if (told || !bought(answer)) return;
      told = true;
      this.onMatch(input, answer);
    };
    const ask = (items: Progress) => this.askItems('match', input, () => this.source.match(input, items));
    const answer = await this.staged(ask, (partial) => { tell(partial); show(partial); }, drawn ? HOLD : 0);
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

  // What is there at once is shown, after `hold` at most; then each step as it comes. Rust says how
  // far an answer goes: in a match nobody chooses runes any more, and that step is not there. A
  // screen that was left asks for no more: whoever is looking now waits for the same turn.
  private async staged<T extends Staged>(ask: (items: Progress) => Promise<T>, show: Publish<T>, hold = 0): Promise<T> {
    let answer = await ask('quick');
    while (answer.items.progress !== 'whole') {
      const partial = answer;
      const waits = hold > 0 && !bought(partial);
      if (!waits && show(partial) === false) throw new StaleBase();
      const slow = waits ? setTimeout(() => show(partial), hold) : undefined;
      answer = await ask(NEXT[partial.items.progress]).finally(() => clearTimeout(slow));
    }
    return answer;
  }
}
