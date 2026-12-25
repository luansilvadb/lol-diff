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
  // What the file says the screens were last told: only a change of it is recorded.
  private lastKey = '';
  // The gold of the latest question, and of the one behind that recommendation.
  private askedGold: number | undefined;
  private toldGold: number | undefined;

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
    this.last = { ...signature, t };
    const moment: Moment = { why, ...momentState(game) };
    // Unless an answer joins it, asking it again takes the gold of the latest question.
    if (this.askedGold !== this.toldGold) moment.buildGold = this.askedGold;
    this.data.moments.push(moment);
    return moment;
  }

  // An answer for the state of `game`, whose moment (if it got one) is `moment`. Null when it
  // tells nothing new.
  advise(game: PlayingGame, moment: Moment | null, advice: Omit<Advised, 'context'>, context: MomentContext): Moment | null {
    this.askedGold = advice.buildGold;
    const stored = { ...advice, context: this.contextOf(context) };
    const key = `${stored.context} ${adviceKey(advice)}`;
    const target = moment && !moment.advice ? moment : null;
    const changed = key !== this.lastKey;
    if (!target && !changed) return null;
    this.lastKey = key;
    this.toldGold = advice.buildGold;
    if (!target) return this.insert({ why: ['advice'], ...momentState(game), advice: stored });
    delete target.buildGold;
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

  // In its place by game time: an answer may come after a later poll made its moment.
  private insert(moment: Moment): Moment {
    const before = this.data.moments.findLastIndex((m) => m.t <= moment.t);
    this.data.moments.splice(before + 1, 0, moment);
    return moment;
  }

  private contextOf(context: MomentContext): number {
    const text = JSON.stringify(context);
    const at = this.data.contexts.findIndex((c) => JSON.stringify(c) === text);
    return at >= 0 ? at : this.data.contexts.push(context) - 1;
  }
}
