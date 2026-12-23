// Follows the client's phases to know which match has just ended and, while the client has not
// listed it, asks for the list again a few times.
import type { RawJson } from '../../core/shared/json.ts';
import { ENDING, type EndedMatch } from './endedMatch.ts';

export const RETRY_MS = 15_000;
export const RETRIES = 8;

// Phases in which the match is still on.
const RUNNING = ['GameStart', 'InProgress', 'Reconnect'];
// Games the client keeps no history of.
const UNLISTED_MODES = ['PRACTICETOOL', 'TFT'];

export interface WaitClient { readonly connected: boolean; readonly lcu: { get(path: string): Promise<RawJson> } }
export interface WaitHooks {
  refresh: () => void;
  // The client's list already has the ended match.
  arrived: (ended: EndedMatch) => boolean;
  changed: (ended: EndedMatch | null) => void;
}

// `at` is null while the match runs.
type Followed = Omit<EndedMatch, 'at'> & { at: number | null };

export class MatchWait {
  private match: Followed | null = null;
  private timer: ReturnType<typeof setInterval> | undefined;

  constructor(private readonly client: WaitClient, private readonly hooks: WaitHooks) {}

  onPhase(phase: string) {
    const running = !!this.match && this.match.at === null;
    if (phase === 'InProgress') {
      if (!running) this.follow();
    } else if (!RUNNING.includes(phase)) {
      if (running) this.end();
      // The app came in after the match.
      else if (!this.match && ENDING.includes(phase)) { this.follow(); this.end(); }
    }
    if (!this.client.connected) this.stop();
  }

  recorded(id: string) {
    if (!this.ended()) return;
    this.match!.recordId = id;
    this.publish();
  }

  // Called on every change of the lists: once the match is there, nothing is left to ask for.
  settle() {
    const ended = this.ended();
    if (ended && this.hooks.arrived(ended)) this.stop();
  }

  clear() {
    this.stop();
    this.match = null;
    this.publish();
  }

  private follow() {
    this.clear();
    const match: Followed = { gameId: null, recordId: null, unlisted: false, at: null };
    this.match = match;
    void this.identify(match);
  }

  private end() {
    const match = this.match!;
    match.at = Date.now();
    this.publish();
    if (match.gameId) this.retry();
    // Whether the list already has it can only be told once the session has named it.
    else void this.identify(match).then(() => { if (match === this.match) this.retry(); });
  }

  // The id the client will list the match under, asked while its session still has it.
  private async identify(match: Followed) {
    let session: RawJson = null;
    try { session = await this.client.lcu.get('/lol-gameflow/v1/session'); } catch { /* told apart without it */ }
    if (match !== this.match || !session) return;
    const id = session.gameData?.gameId;
    if (id) match.gameId = String(id);
    // Only ever set: after the match the session may already describe the lobby again.
    match.unlisted ||= UNLISTED_MODES.includes(session.gameData?.queue?.gameMode || session.map?.gameMode);
    this.publish();
  }

  private retry() {
    this.stop();
    const ended = this.ended();
    if (!ended || ended.unlisted || !this.client.connected || this.hooks.arrived(ended)) return;
    let tries = 0;
    this.timer = setInterval(() => {
      tries += 1;
      if (tries >= RETRIES) this.stop();
      this.hooks.refresh();
    }, RETRY_MS);
  }

  private stop() {
    clearInterval(this.timer);
    this.timer = undefined;
  }

  private ended(): EndedMatch | null {
    const match = this.match;
    return match && match.at !== null ? { ...match, at: match.at } : null;
  }

  private publish() { this.hooks.changed(this.ended()); }
}
