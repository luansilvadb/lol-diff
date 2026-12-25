// The moments of the match being followed, in memory: which polls and answers become one.
import type { Db } from '../../data/types.ts';
import type { GameMode } from '../../lcu/types.ts';
import type { PlayingGame } from '../../live/types.ts';
import { REMAKE_SECONDS } from '../../matches/types.ts';
import { adviceKey } from './advised.ts';
import { momentState } from './momentState.ts';
import { sameMatch } from './sameMatch.ts';
import { reasonsFor, signatureOf, type Signature } from './triggers.ts';
import { MOMENTS_VERSION, type Advised, type Moment, type MomentContext, type MomentsFile } from './types.ts';

export class MomentLog {
  readonly data: MomentsFile;
  // The name of its file, once it has one; `gone` once the player deleted it.
  file: string | null = null;
  gone = false;
  // While the match is on screen: clearing the history leaves such a one alone.
  live = true;
  private last: (Signature & { t: number }) | null = null;
  // Recommendations recorded since the items last changed: the view and the widget may answer
  // with different gold, and going back and forth between the two is not news.
  private readonly seen = new Set<string>();
  private lastKey = '';

  constructor(game: PlayingGame, { app, patch }: { app: string | null; patch: string | null }, now = Date.now()) {
    const clock = now - game.gameTime * 1000;
    const { championId, team, position: role } = game.me;
    this.data = {
      version: MOMENTS_VERSION,
      match: {
        startedAt: new Date(clock).toISOString(), clock, duration: 0, championId, team, role,
        mode: 'unknown', queueId: null, short: true, app, patch, result: null, historyId: null,
      },
      contexts: [],
      moments: [],
    };
  }

  continues(game: PlayingGame, now = Date.now()): boolean {
    const { championId, team } = game.me;
    return sameMatch(this.data.match, { championId, team, clock: now - game.gameTime * 1000, duration: game.gameTime });
  }

  // The moment of this poll, or null when nothing worth one happened.
  poll(db: Db, game: PlayingGame, mode: GameMode | null, now = Date.now()): Moment | null {
    const t = Math.round(game.gameTime);
    Object.assign(this.data.match, { clock: now - game.gameTime * 1000, duration: t, short: t < REMAKE_SECONDS });
    if (mode) Object.assign(this.data.match, { mode: mode.key, queueId: mode.queueId });
    const signature = signatureOf(db, game);
    const why = reasonsFor(signature, t, this.last);
    if (!why.length) return null;
    if (why.includes('items') || why.includes('finished')) this.seen.clear();
    this.last = { ...signature, t };
    return this.add({ why, ...momentState(game) });
  }

  // An answer for the state of `game`, whose moment (if it got one) is `moment`. Null when it
  // tells nothing new.
  advise(game: PlayingGame, moment: Moment | null, advice: Omit<Advised, 'context'>, context: MomentContext): Moment | null {
    const key = adviceKey(advice);
    const target = moment && !moment.advice ? moment : null;
    if (!target && this.seen.has(key)) return null;
    const changed = key !== this.lastKey;
    this.lastKey = key;
    this.seen.add(key);
    const stored = { ...advice, context: this.contextOf(context) };
    if (!target) return this.add({ why: ['advice'], ...momentState(game), advice: stored });
    target.advice = stored;
    if (changed) target.why.push('advice');
    return target;
  }

  // Takes over what was saved of this match before the app restarted.
  adopt(saved: MomentsFile) {
    const offset = saved.contexts.length;
    const own = this.data.moments;
    for (const moment of own) {
      if (moment.advice) moment.advice.context += offset;
      moment.why = moment.why.map((why) => (why === 'start' ? 'resume' : why));
    }
    this.data.moments = [...saved.moments, ...own];
    this.data.contexts = [...saved.contexts, ...this.data.contexts];
    this.data.match.startedAt = saved.match.startedAt;
  }

  private add(moment: Moment): Moment {
    this.data.moments.push(moment);
    return moment;
  }

  private contextOf(context: MomentContext): number {
    const text = JSON.stringify(context);
    const at = this.data.contexts.findIndex((c) => JSON.stringify(c) === text);
    return at >= 0 ? at : this.data.contexts.push(context) - 1;
  }
}
