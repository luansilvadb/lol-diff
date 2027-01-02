// The places of the Draft that say a win rate: while nobody else is in the draft a champion has none.
import { createElement, type ReactNode } from 'react';
import { test } from 'vitest';
import assert from 'node:assert';
import type { CounterPick } from '../../../src/core/recommendation/generatedTypes.ts';
import { FocusHero } from '../../../src/features/champSelect/components/FocusHero.tsx';
import { PickerGrid } from '../../../src/features/champSelect/components/PickerGrid.tsx';
import { PickReasons } from '../../../src/features/champSelect/components/PickReasons.tsx';
import { RecCard } from '../../../src/features/champSelect/components/RecCard.tsx';
import { RecStrip } from '../../../src/features/champSelect/components/RecStrip.tsx';
import { DatabaseService } from '../../../src/features/database/index.ts';
import { ServiceRegistry } from '../../../src/shared/hooks/services.tsx';
import { I18nService } from '../../../src/shared/i18n/I18nService.ts';
import { Translator } from '../../../src/shared/i18n/Translator.ts';
import { Store } from '../../../src/shared/lib/Store.ts';
import { data, draw, t, words } from '../../draw.ts';
import { fixture } from '../../helpers.ts';

const pick = (sure: boolean): CounterPick =>
  ({ id: 'Ahri', score: 4, measured: sure, reasons: [{ key: 'reason.inPool', delta: 1 }] });

function html(screen: ReactNode): string {
  const registry = new ServiceRegistry();
  registry.add(I18nService, new I18nService()).store.set({ translator: new Translator('en') });
  registry.add(DatabaseService, fixture<DatabaseService>({ store: new Store({ data }) }));
  return draw(registry, screen);
}

const read = (screen: ReactNode) => words(html(screen)).join(' | ');

const PLACES: Record<string, (rec: CounterPick) => ReactNode> = {
  card: (rec) => createElement(RecCard, { rec, place: 0, active: false, onClick: () => {} }),
  focus: (rec) => createElement(FocusHero, { pick: rec, championId: rec.id }),
  grid: (rec) => createElement(PickerGrid, {
    champions: [{ id: rec.id, name: 'Ahri' }] as never, taken: new Set<string>(), marked: [], scores: rec.measured ? { [rec.id]: rec.score } : {}, onPick: () => {},
  }),
};

for (const [place, screen] of Object.entries(PLACES)) {
  test(`${place}: a measured champion says its rate, one without a measurement says none`, () => {
    const [sure, unsure] = [read(screen(pick(true))), read(screen(pick(false)))];

    assert.match(sure, /54%/);
    assert.match(unsure, /Ahri/);
    assert.doesNotMatch(unsure, /[%—]/);
  });
}

test('the details say what the rate means only when there is one', () => {
  const [sure, unsure] = [true, false].map((measured) => read(createElement(PickReasons, { pick: pick(measured) })));

  assert.deepStrictEqual([sure, unsure].map((text) => text.includes(t('draft.scoreHint'))), [true, false]);
});

test('while nobody else is in the draft the picks are called the most played, not the best', () => {
  const title = (rec: CounterPick) => read(createElement(RecStrip, { recs: [rec], focus: null, role: 'JUNGLE', onPick: () => {} }));

  assert.ok(title(pick(true)).startsWith(t('draft.recommendations')));
  assert.ok(title({ ...pick(false), score: 0, reasons: [] }).startsWith(t('draft.mostPlayed')));
});

test('a card with no reason to give keeps no room for one', () => {
  const room = (rec: CounterPick) => html(PLACES.card(rec)).includes('draft-rec-why');

  assert.deepStrictEqual([room(pick(true)), room({ ...pick(false), reasons: [] })], [true, false]);
});

test('the row has everyone for the lane, not only those in sight', () => {
  const recs = data.champions.slice(0, 20).map(({ id }) => ({ ...pick(true), id }));
  const row = html(createElement(RecStrip, { recs, focus: null, role: 'MIDDLE', onPick: () => {} }));

  assert.strictEqual(row.match(/class="draft-rec"/g)?.length, 20);
});
