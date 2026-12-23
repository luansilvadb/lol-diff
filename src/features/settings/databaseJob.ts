// What was last asked of the database (a check for a newer patch or a download) and how it went.
// It outlives the screen, so leaving Settings during a download loses nothing.
import { errorMessage } from '../../platform/index.ts';
import { Store } from '../../shared/lib/Store.ts';

export type DatabaseStatus =
  | { kind: 'info' }
  | { kind: 'checking' }
  | { kind: 'upToDate' }
  | { kind: 'outdated'; latest: string }
  | { kind: 'downloading' }
  | { kind: 'updated' }
  | { kind: 'failed'; error: string };

export interface JobDatabase {
  checkUpdate(): Promise<{ latest: string; outdated: boolean }>;
  update(lang: string): Promise<unknown>;
}

export class DatabaseJob {
  readonly store = new Store<{ status: DatabaseStatus }>({ status: { kind: 'info' } });

  constructor(private readonly database: JobDatabase) {}

  async check() {
    if (!this.start({ kind: 'checking' })) return;
    try {
      const { latest, outdated } = await this.database.checkUpdate();
      this.store.set({ status: outdated ? { kind: 'outdated', latest } : { kind: 'upToDate' } });
    } catch (e) { this.fail(e); }
  }

  async download(lang: string) {
    if (!this.start({ kind: 'downloading' })) return;
    try {
      await this.database.update(lang);
      this.store.set({ status: { kind: 'updated' } });
    } catch (e) { this.fail(e); }
  }

  // Refused while another request runs.
  private start(status: DatabaseStatus): boolean {
    const { kind } = this.store.get().status;
    if (kind === 'checking' || kind === 'downloading') return false;
    this.store.set({ status });
    return true;
  }

  private fail(e: unknown) { this.store.set({ status: { kind: 'failed', error: errorMessage(e) } }); }
}
