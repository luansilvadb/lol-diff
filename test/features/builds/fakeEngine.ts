// The engine in the app's context with everything around it faked: each command of Rust answers
// for the database on screen until a test says otherwise, and so does the client with its rune
// pages.
import { vi } from 'vitest';
import type { LearningEntry } from '../../../src/core/history/types.ts';
import type { WantedPages, Worked } from '../../../src/core/recommendation/generatedTypes.ts';
import type { ClientService } from '../../../src/features/client/index.ts';
import type { DatabaseService } from '../../../src/features/database/index.ts';
import type { MatchHistoryService } from '../../../src/features/matchHistory/index.ts';
import type { SettingsService } from '../../../src/features/settings/index.ts';
import { EngineService } from '../../../src/features/builds/EngineService.ts';
import { fixture } from '../../helpers.ts';

export const answered = (answer: unknown, release = 1, revision = 1) => ({ release, revision, answer });

// A page as the client lists the ones it recommends.
export const CLIENT_PAGE = {
  primaryPerkStyleId: 8100, secondaryPerkStyleId: 8200, summonerSpellIds: [4, 14],
  perks: [8112, 8139, 8138, 8135, 8226, 8210, 5008, 5008, 5001].map((id) => ({ id })),
};

// Nothing more to wait for.
export const WHOLE: Worked = { progress: 'whole' };

export const WANTED: WantedPages = { championKey: 103, role: 'MIDDLE' };

export function fakeEngine() {
  let history: LearningEntry[] = [];
  let uploads = 0;
  const data = { version: 1, release: 1, revision: 1, champ: (id: string | null) => (id ? { key: 103, id } : null) };
  const client = { connected: false, mastery: {}, pickable: [] as number[], lcu: { get: vi.fn(async (): Promise<unknown> => [CLIENT_PAGE]) } };
  const command = (answer: unknown) => vi.fn(async (_request: unknown, _items?: unknown): Promise<unknown> => answered(answer));
  const source = {
    history: vi.fn(async () => ++uploads),
    draft: command({ opponent: null, all: [] }),
    focus: command({ kit: null, wantedPages: null, items: WHOLE }),
    champion: command({ kit: null, wantedPages: null, items: WHOLE }),
    match: command({ wantedPages: null, items: WHOLE }),
    loading: command({ opponent: null }),
  };
  const settings = { value: { pool: {}, counterOverrides: {} } };
  const engine = new EngineService(
    fixture(source), fixture<DatabaseService>({ data }), fixture<SettingsService>(settings),
    fixture<ClientService>(client), fixture<MatchHistoryService>({ learnFrom: () => history }),
  );
  return {
    engine, source, data, client, settings,
    // Another list of saved matches, as after a match is recorded.
    record: (id: string) => { history = [fixture<LearningEntry>({ id, enemies: [], items: [] })]; },
    // The engine built without the client's pages and asks for them; with them, it is done.
    wantPages: (command: 'focus' | 'champion' | 'match') => source[command].mockImplementation(async (request) => {
      const read = !!(request as { pages: Record<string, unknown> | null }).pages?.MIDDLE;
      return answered({ kit: null, items: WHOLE, wantedPages: read ? null : WANTED, pages: (request as { pages: unknown }).pages });
    }),
  };
}
