// The saved matches the engine learns from, sent to Rust once per list: the questions then name
// them by the version Rust gives, so a thousand matches do not cross with every one.
import type { LearningEntry } from '../../core/history/types.ts';
import { isStaleHistory, type EngineSource } from '../../platform/index.ts';
import type { MatchHistoryService } from '../matchHistory/index.ts';
import { StaleBase } from './StaleBase.ts';

// Only what the engine reads: a recorded match also carries its purchases and gold by the minute.
function read(entry: LearningEntry): LearningEntry {
  if (!entry) return entry;
  const { id, championId, role, opponentId, enemies, items, win } = entry;
  const seen = enemies && enemies.map((e) => e && { championId: e.championId, position: e.position, items: e.items });
  return { id, championId, role, opponentId, enemies: seen, items, win };
}

export class SentHistory {
  private sent: { list: LearningEntry[]; version: Promise<number> } | null = null;

  constructor(private readonly source: Pick<EngineSource, 'history'>, private readonly history: Pick<MatchHistoryService, 'learnFrom'>) {}

  private version(list: LearningEntry[]): Promise<number> {
    if (!list.length) return Promise.resolve(0);
    if (this.sent?.list !== list) {
      const version = this.source.history({ entries: list.map(read) });
      this.sent = { list, version };
      // A failed upload is tried again by the next question.
      version.catch(() => { this.sent = null; });
    }
    return this.sent.version;
  }

  // Asks a question that learns from the saved matches.
  async with<T>(ask: (version: number) => Promise<T>): Promise<T> {
    const list = this.history.learnFrom();
    try {
      return await ask(await this.version(list));
    } catch (error) {
      if (!isStaleHistory(error)) throw error;
      // Another list took its place: whoever asked has a newer question on the way.
      if (this.history.learnFrom() !== list) throw new StaleBase();
      this.sent = null;
      return ask(await this.version(list));
    }
  }
}
