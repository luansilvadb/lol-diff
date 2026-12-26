// What is kept of a recommendation the player disagreed with.
import { test } from 'vitest';
import assert from 'node:assert';
import type { WhyCard, WhyRequest } from '../../../src/core/recommendation/generatedTypes.ts';
import { ReportService } from '../../../src/features/builds/ReportService.ts';
import type { DatabaseService } from '../../../src/features/database/index.ts';
import { fixture, nodeStorage, tempDir } from '../../helpers.ts';

const now = new Date('2026-12-25T21:15:30.123Z');
const request = fixture<WhyRequest>({ question: { me: { champion: "Kai'Sa", items: [1] }, minute: 14 }, order: [2, 3], item: 2 });
const card = fixture<WhyCard>({ known: true, fights: [0, 0, 1] });
const database = fixture<DatabaseService>({ data: { release: 12, revision: 3, db: { meta: { version: '16.24.1' } } } });

test('the whole question, the answer, the version of the data and the note go beside the history', async () => {
  const storage = nodeStorage(tempDir());
  const reports = new ReportService(storage, database, { folder: 'profiles/me' });
  reports.app = '1.4.0';
  await reports.save(request, card, '  não ajuda contra tanque ', now);

  const saved = await storage.read('profiles/me/reports/20261225T211530Z_KaiSa.json');
  assert.deepStrictEqual(JSON.parse(saved ?? 'null'), {
    version: 1, savedAt: now.toISOString(), app: '1.4.0', base: { release: 12, revision: 3, patch: '16.24.1' },
    note: 'não ajuda contra tanque', request, answer: card,
  });
});

test('without an account, a note or an answer yet, the question is kept all the same', async () => {
  const storage = nodeStorage(tempDir());
  await new ReportService(storage, database, { folder: null }).save(request, null, '', now);

  const [file] = await storage.list('reports');
  const saved = JSON.parse((await storage.read(`reports/${file}`)) ?? 'null');
  assert.deepStrictEqual([saved.request, saved.answer, saved.note], [request, null, '']);
});
