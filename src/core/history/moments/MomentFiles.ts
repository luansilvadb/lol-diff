// The folder of moments in the account's profile: one file per match, the latest LIMIT of them.
// The app's storage cannot delete a file, so a deleted one is emptied, renamed to free-… and
// taken by the next match; past the limit the oldest is renamed and overwritten.
import { joinPath, type Storage } from '../../shared/storage.ts';
import type { MomentLog } from './MomentLog.ts';
import { readMoments } from './readMoments.ts';
import { sameMatch } from './sameMatch.ts';
import type { MomentsFile } from './types.ts';

export const LIMIT = 50;

// "20261224T210305Z_Diana.json", then "…_Diana_<history id>.json": sorted by name is sorted by
// time, and the owner can find "yesterday's Diana" by looking at the folder.
export function fileName({ startedAt, championId, historyId }: MomentsFile['match']): string {
  const stamp = startedAt.replace(/\.\d+Z$/, 'Z').replace(/[-:]/g, '');
  const parts = [stamp, championId ?? 'unknown', historyId].filter(Boolean);
  return `${parts.map((p) => String(p).replace(/[^A-Za-z0-9]/g, '')).join('_')}.json`;
}

const isFree = (name: string) => name.startsWith('free-');

export class MomentFiles {
  private dir: string | null = null;
  private current: MomentLog | null = null;
  // Renames and writes go one after the other.
  private queue: Promise<void> = Promise.resolve();

  constructor(private readonly storage: Storage) {}

  // The account's profile folder; nothing is written before there is one.
  use(profile: string) { this.dir = joinPath(profile, 'moments'); }

  save(log: MomentLog): Promise<void> {
    return this.run(async (dir) => {
      if (log.gone) return;
      this.current = log;
      const before = log.file ?? await this.resume(dir, log);
      const name = fileName(log.data.match);
      if (before && before !== name) await this.storage.rename(joinPath(dir, before), joinPath(dir, name));
      if (!before) await this.makeRoom(dir, name);
      log.file = name;
      await this.storage.write(joinPath(dir, name), JSON.stringify(log.data));
    });
  }

  // The files of one entry of the history.
  remove(historyId: string): Promise<void> {
    return this.run(async (dir) => {
      if (this.current?.data.match.historyId === historyId) this.current.gone = true;
      const names = (await this.names(dir)).filter((n) => n.endsWith(`_${historyId}.json`));
      for (const name of names) await this.wipe(dir, name);
    });
  }

  // Every saved match; one still being played is not in the history yet and stays.
  clear(): Promise<void> {
    return this.run(async (dir) => {
      const running = this.current?.live ? this.current.file : null;
      if (this.current && !running) this.current.gone = true;
      for (const name of await this.names(dir)) if (!isFree(name) && name !== running) await this.wipe(dir, name);
    });
  }

  // The names in use and free, oldest first.
  private async names(dir: string): Promise<string[]> {
    return (await this.storage.list(dir)).filter((n) => n.endsWith('.json')).sort();
  }

  // The latest file, when it is this same match seen before the app restarted.
  private async resume(dir: string, log: MomentLog): Promise<string | null> {
    const latest = (await this.names(dir)).filter((n) => !isFree(n)).pop();
    const saved = latest ? readMoments(await this.storage.read(joinPath(dir, latest))) : null;
    if (!latest || !saved || saved.match.historyId || saved.match.result || !sameMatch(saved.match, log.data.match)) return null;
    log.adopt(saved);
    return latest;
  }

  private async makeRoom(dir: string, name: string) {
    const names = await this.names(dir);
    const used = names.filter((n) => !isFree(n));
    const reused = names.find(isFree) ?? (used.length >= LIMIT ? used[0] : null);
    if (reused) await this.storage.rename(joinPath(dir, reused), joinPath(dir, name));
  }

  private async wipe(dir: string, name: string) {
    await this.storage.write(joinPath(dir, name), '');
    await this.storage.rename(joinPath(dir, name), joinPath(dir, `free-${name.split('_')[0].replace('.json', '')}.json`));
  }

  private run(op: (dir: string) => Promise<void>): Promise<void> {
    const dir = this.dir;
    if (dir === null) return this.queue;
    this.queue = this.queue.then(() => op(dir)).catch((e) => console.error('[moments]', e));
    return this.queue;
  }
}
