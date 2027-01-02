// The engine in the app's context with everything around it faked: each command of Rust answers
// for the database on screen until a test says otherwise.
import { vi } from 'vitest';
import type { LearningEntry } from '../../../src/core/history/types.ts';
import type { ClientService } from '../../../src/features/client/index.ts';
import type { DatabaseService } from '../../../src/features/database/index.ts';
import type { MatchHistoryService } from '../../../src/features/matchHistory/index.ts';
import type { SettingsService } from '../../../src/features/settings/index.ts';
import { EngineService } from '../../../src/features/builds/EngineService.ts';
import { fixture } from '../../helpers.ts';

export const answered = (answer: unknown, release = 1, revision = 1) => ({ release, revision, answer });

export function fakeEngine() {
  let history: LearningEntry[] = [];
  let uploads = 0;
  const data = { version: 1, release: 1, revision: 1, champ: (id: string | null) => (id ? { key: 103, id } : null) };
  const command = (answer: unknown) => vi.fn(async (_request: unknown): Promise<unknown> => answered(answer));
  const source = {
    history: vi.fn(async () => ++uploads),
    draft: command({ opponent: null, all: [] }),
    focus: command({ pick: null, build: null, buildError: null }),
    champion: command({ matchups: { strong: [], weak: [] }, build: null, buildError: null }),
    match: command({}),
    loading: command({ opponent: null }),
  };
  const engine = new EngineService(
    fixture(source), fixture<DatabaseService>({ data }), fixture<SettingsService>({ value: { pool: {} } }),
    fixture<ClientService>({ connected: false, mastery: {}, pickable: [] }), fixture<MatchHistoryService>({ learnFrom: () => history }),
  );
  return {
    engine, source, data,
    // Another list of saved matches, as after a match is recorded.
    record: (id: string) => { history = [fixture<LearningEntry>({ id, enemies: [], items: [] })]; },
  };
}
