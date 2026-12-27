// The places of the Draft that say a win rate, drawn with and without a measurement: without one
// there is a dash in place of the number, and the champion in focus and its card say why.
import { createElement, type ReactNode } from 'react';
import { test } from 'vitest';
import assert from 'node:assert';
import type { CounterPick } from '../../../src/core/recommendation/generatedTypes.ts';
import { FocusHero } from '../../../src/features/champSelect/components/FocusHero.tsx';
import { MoreCounters } from '../../../src/features/champSelect/components/MoreCounters.tsx';
import { PickerGrid } from '../../../src/features/champSelect/components/PickerGrid.tsx';
import { PickReasons } from '../../../src/features/champSelect/components/PickReasons.tsx';
import { RecCard } from '../../../src/features/champSelect/components/RecCard.tsx';
import { DatabaseService } from '../../../src/features/database/index.ts';
import { ServiceRegistry } from '../../../src/shared/hooks/services.tsx';
import { I18nService } from '../../../src/shared/i18n/I18nService.ts';
import { Translator } from '../../../src/shared/i18n/Translator.ts';
import { Store } from '../../../src/shared/lib/Store.ts';
import { fixture } from '../../helpers.ts';
import { data, draw, t, words } from '../builds/stages.ts';

// More points than any place shows, and a weak one, so that the reason without weight has to be kept.
const POINTS = [
  { key: 'reason.inPool', delta: 1 }, { key: 'reason.laterStronger', delta: 0.9 }, { key: 'reason.onlyPhysical', delta: 0.8 },
  { key: 'reason.onlyMagic', delta: 0.7 }, { key: 'reason.laterWeaker', delta: -0.9 },
];
const FEW = { key: 'reason.fewMatches', delta: 0 };

function pick(sure: boolean): CounterPick {
  const reasons = sure ? POINTS : [...POINTS.slice(0, 4), FEW, POINTS[4]];
  return { id: 'Ahri', score: 4, measured: sure ? { matches: 500, margin: 0.1 } : null, reasons };
}

function read(screen: ReactNode): string[] {
  const registry = new ServiceRegistry();
  registry.add(I18nService, new I18nService()).store.set({ translator: new Translator('en') });
  registry.add(DatabaseService, fixture<DatabaseService>({ store: new Store({ data }) }));
  return words(draw(registry, screen));
}

// Each draws the champion of a pick as the draft does, and says where it gives the reason.
const PLACES: [string, (rec: CounterPick) => ReactNode, string | null][] = [
  ['card', (rec) => createElement(RecCard, { rec, place: 0, count: 1, active: false, onClick: () => {} }), 'draft.short.fewMatches'],
  ['focus', (rec) => createElement(FocusHero, { pick: rec, championId: rec.id, opponent: null }), 'reason.fewMatches'],
  ['grid', (rec) => createElement(PickerGrid, {
    champions: [{ id: rec.id, name: 'Ahri' }] as never, taken: new Set<string>(), marked: [], scores: { [rec.id]: rec.score },
    measured: new Set(rec.measured ? [rec.id] : []), onPick: () => {},
  }), null],
  ['more counters', (rec) => createElement(MoreCounters, { recs: [rec], onPick: () => {} }), null],
];

for (const [place, screen, reason] of PLACES) {
  test(`${place}: a measured champion says its rate, one without a measurement a dash`, () => {
    const [sure, unsure] = [read(screen(pick(true))), read(screen(pick(false)))];
    const said = (list: string[], text: string) => list.join(' ').toLowerCase().includes(text.toLowerCase());

    assert.ok(sure.includes('54%') && !sure.includes('—'), sure.join(' | '));
    assert.ok(unsure.includes('—') && !unsure.some((text) => text.includes('%')), unsure.join(' | '));
    if (!reason) return;
    assert.ok(said(unsure, t(reason)), unsure.join(' | '));
    assert.ok(!said(sure, t(reason)), sure.join(' | '));
  });
}

test('the details say what the score means, and over how many matches only when it was measured', () => {
  const [sure, unsure] = [true, false].map((measured) => read(createElement(PickReasons, { pick: pick(measured) })).join(' '));

  for (const text of [sure, unsure]) assert.ok(text.includes(t('draft.scoreHint')), text);
  assert.ok(sure.includes(t('draft.measured', { n: 500 })));
  assert.ok(!unsure.includes(t('draft.measured', { n: 500 })) && !unsure.includes('real matches'), unsure);
});
