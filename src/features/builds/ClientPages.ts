// The rune pages the client recommends, read once per champion and role. Which one a build takes
// is decided by the engine.
import type { Role } from '../../core/data/types.ts';
import { recommendedPages, type ClientPage } from '../../core/lcu/perks.ts';
import type { WantedPages } from '../../core/recommendation/generatedTypes.ts';
import type { ClientService } from '../client/index.ts';

// By role ('' without one); null without a client, and the build keeps its own runes.
export type ReadPages = Record<string, ClientPage[]> | null;

export interface PagesRead { pages: ReadPages; failed: boolean }

export class ClientPages {
  private readonly cache = new Map<number, Record<string, ClientPage[]>>();
  // Reads on their way: a window and whoever prepared it share one.
  private readonly coming = new Map<string, Promise<PagesRead>>();

  constructor(private readonly client: ClientService) {}

  of(championKey: number): ReadPages {
    return this.client.connected ? { ...this.cache.get(championKey) } : null;
  }

  // The pages to send along with the next question. A failed read sends none and is not kept.
  read(wanted: WantedPages): Promise<PagesRead> {
    const id = `${wanted.championKey} ${wanted.role ?? ''}`;
    let read = this.coming.get(id);
    if (!read) {
      read = this.fetch(wanted).finally(() => this.coming.delete(id));
      this.coming.set(id, read);
    }
    return read;
  }

  private async fetch({ championKey, role }: WantedPages): Promise<PagesRead> {
    try {
      const pages = await recommendedPages(this.client.lcu, championKey, role as Role | null);
      this.cache.set(championKey, { ...this.cache.get(championKey), [role ?? '']: pages });
      return { pages: this.of(championKey), failed: false };
    } catch {
      return { pages: { ...this.of(championKey), [role ?? '']: [] }, failed: true };
    }
  }
}
