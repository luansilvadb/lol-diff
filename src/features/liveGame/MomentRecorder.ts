// Records the moments of the running match: every poll and every answer the screens got go
// through here. The file is written as the match goes, so that closing the app loses seconds of
// it, but not at every poll.
import { advisedOf, learnedOf } from '../../core/history/moments/advised.ts';
import type { MomentFiles } from '../../core/history/moments/MomentFiles.ts';
import { MomentLog } from '../../core/history/moments/MomentLog.ts';
import type { Moment } from '../../core/history/moments/types.ts';
import type { LearningEntry } from '../../core/history/types.ts';
import type { GameMode } from '../../core/lcu/types.ts';
import type { PlayingGame } from '../../core/live/types.ts';
import type { MatchAnswer, MatchRequest } from '../../core/recommendation/generatedTypes.ts';
import type { MatchInput } from '../builds/index.ts';
import type { GameData } from '../database/index.ts';
import { matchInput } from './gameModel.ts';

export const SAVE_EVERY_MS = 10_000;
// An answer may come a few polls after its question, while the client reads its rune pages.
const RECENT = 4;

export interface AskedWith {
  pages: MatchRequest['pages'];
  history: LearningEntry[];
  release: number | null;
  revision: number | null;
}

interface Polled { game: PlayingGame; moment: Moment | null }

export class MomentRecorder {
  // The app's version, known a moment after start.
  app: string | null = null;
  private log: MomentLog | null = null;
  private recent: Polled[] = [];
  // The latest of them an answer came for.
  private answered: Polled | null = null;
  private savedAt = 0;
  private dirty = false;

  constructor(private readonly files: MomentFiles) {}

  update(game: PlayingGame, mode: GameMode | null, { db }: Pick<GameData, 'db'>) {
    if (!this.log?.continues(game)) {
      this.pause();
      this.log = new MomentLog(game, { app: this.app, patch: db.meta?.version ?? null });
      this.savedAt = 0;
    }
    this.log.live = true;
    const moment = this.log.poll(db, game, mode);
    this.recent = [...this.recent.slice(1 - RECENT), { game, moment }];
    if (moment) this.dirty = true;
    const { match } = this.log.data;
    const ended = !!game.result && !match.result;
    if (ended) { match.result = game.result; this.dirty = true; }
    if (ended || Date.now() - this.savedAt >= SAVE_EVERY_MS) this.flush();
  }

  // Only an answer to a question made from one of the latest polls belongs to this match.
  advised(input: MatchInput, answer: MatchAnswer, { pages, history, release, revision }: AskedWith) {
    const asked = JSON.stringify(input);
    const entry = [...this.recent].reverse().find((r) => JSON.stringify(matchInput(r.game, input.buildGold)) === asked);
    if (!entry || !this.log) return;
    // A screen only shows the answer to its latest question: one about an earlier poll than the
    // last answered came too late to be shown.
    if (this.answered && this.recent.indexOf(entry) < this.recent.indexOf(this.answered)) return;
    this.answered = entry;
    const context = { release, revision, pages, learned: learnedOf(history, input.me.championId) };
    const moment = this.log.advise(entry.game, entry.moment, advisedOf(answer, input.buildGold), context);
    if (!moment) return;
    entry.moment = moment;
    this.dirty = true;
  }

  // The match left the screen (it ended, or the client lost it): all of it goes to disk.
  pause() {
    if (this.log) this.log.live = false;
    this.recent = [];
    this.flush();
  }

  // The match went into the history: deleting it there has to find this file.
  link(historyId: string, championId: string) {
    if (this.log?.data.match.championId !== championId) return;
    this.log.data.match.historyId = historyId;
    this.dirty = true;
    this.flush();
  }

  private flush() {
    if (!this.log || !this.dirty) return;
    this.dirty = false;
    this.savedAt = Date.now();
    void this.files.save(this.log);
  }
}
