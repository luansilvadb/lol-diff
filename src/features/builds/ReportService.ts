// Recommendations the player disagreed with, saved on this computer and sent nowhere: one file each,
// beside the account's history, with all it takes to work it out again
// (`cargo run -p engine --example ask -- <file>`).
import type { WhyCard, WhyRequest } from '../../core/recommendation/generatedTypes.ts';
import { joinPath, type Storage } from '../../core/shared/storage.ts';
import type { DatabaseService } from '../database/index.ts';
import type { MatchHistoryService } from '../matchHistory/index.ts';

const REPORTS_VERSION = 1;

export class ReportService {
  // The app's version, known a moment after start.
  app: string | null = null;

  constructor(
    private readonly storage: Storage,
    private readonly database: DatabaseService,
    private readonly history: Pick<MatchHistoryService, 'folder'>,
  ) {}

  // `card`: what the player was told of the reasons, if anything was.
  async save(request: WhyRequest, card: WhyCard | null, note: string, now = new Date()): Promise<void> {
    const { release = null, revision = null, db } = this.database.data ?? {};
    const base = { release, revision, patch: db?.meta?.version ?? null };
    const file = { version: REPORTS_VERSION, savedAt: now.toISOString(), app: this.app, base, note: note.trim(), request, answer: card };
    const stamp = now.toISOString().replace(/[-:]|\.\d+/g, '');
    const champion = (request.question.me.champion ?? 'unknown').replace(/[^A-Za-z0-9]/g, '');
    await this.storage.write(joinPath(this.history.folder, 'reports', `${stamp}_${champion}.json`), JSON.stringify(file, null, 1));
  }
}
