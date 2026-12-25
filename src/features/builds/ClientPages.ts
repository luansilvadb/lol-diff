// The rune pages the client recommends, read once per champion and role. Which one a build takes
// is decided by the engine.
import type { Role } from '../../core/data/types.ts';
import { recommendedPages, type ClientPage } from '../../core/lcu/perks.ts';
import type { WantedPages } from '../../core/recommendation/generatedTypes.ts';
import type { ClientService } from '../client/index.ts';

// By role ('' without one); null without a client, and the build keeps its own runes.
export type ReadPages = Record<string, ClientPage[]> | null;

export class ClientPages {
  private readonly cache = new Map<number, Record<string, ClientPage[]>>();

  constructor(private readonly client: ClientService) {}

  of(championKey: number): ReadPages {
    return this.client.connected ? { ...this.cache.get(championKey) } : null;
  }

  // The pages to send along with the next question. A failed read sends none and is not kept.
  async read({ championKey, role }: WantedPages): Promise<ReadPages> {
    try {
      const pages = await recommendedPages(this.client.lcu, championKey, role as Role | null);
      this.cache.set(championKey, { ...this.cache.get(championKey), [role ?? '']: pages });
      return this.of(championKey);
    } catch {
      return { ...this.of(championKey), [role ?? '']: [] };
    }
  }
}
