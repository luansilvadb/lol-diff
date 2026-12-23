// App self-update from GitHub Releases: checked a few seconds after start and, when there is a
// newer version, downloaded right away in the background. Nothing restarts by itself: the player
// installs from the banner, or gets the version the next time the app opens. Off in development.
import { errorMessage, type UpdaterAdapter } from '../../platform/index.ts';
import { Store } from '../../shared/lib/Store.ts';

export type UpdatePhase = 'dev' | 'idle' | 'checking' | 'latest' | 'downloading' | 'downloaded' | 'error';
export interface UpdateState { state: UpdatePhase; version?: string; pct?: number; error?: string }

const FIRST_CHECK_MS = 5000;

export class AppUpdateService {
  readonly store: Store<UpdateState>;

  constructor(private readonly updater: UpdaterAdapter, private readonly packaged: boolean) {
    this.store = new Store<UpdateState>({ state: packaged ? 'idle' : 'dev' });
  }

  start() {
    if (this.packaged) setTimeout(() => { void this.check(); }, FIRST_CHECK_MS);
  }

  async check() {
    // The first check can fire while one asked for in Settings is still running.
    const { state } = this.store.get();
    if (!this.packaged || state === 'checking' || state === 'downloading') return;
    this.store.set({ state: 'checking' });
    try {
      const update = await this.updater.check();
      if (!update) {
        this.store.set({ state: 'latest' });
        return;
      }
      this.store.set({ state: 'downloading', version: update.version, pct: 0 });
      // A progress message may arrive after the download has resolved.
      await this.updater.download((pct) => { if (this.store.get().state === 'downloading') this.store.set({ pct }); });
      this.store.set({ state: 'downloaded' });
    } catch (e) {
      this.store.set({ state: 'error', error: errorMessage(e) });
    }
  }

  async install() {
    try { await this.updater.install(); } catch (e) { this.store.set({ state: 'error', error: errorMessage(e) }); }
  }
}
