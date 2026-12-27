// How a team slot in champion select tells a champion only pointed at from a confirmed one.
import { createElement } from 'react';
import { test } from 'vitest';
import assert from 'node:assert';
import { ChampSelectService } from '../../../src/features/champSelect/ChampSelectService.ts';
import { TeamColumn } from '../../../src/features/champSelect/components/TeamColumn.tsx';
import type { DraftModel, Side } from '../../../src/features/champSelect/types.ts';
import { DatabaseService } from '../../../src/features/database/index.ts';
import { ServiceRegistry } from '../../../src/shared/hooks/services.tsx';
import { I18nService } from '../../../src/shared/i18n/I18nService.ts';
import { Translator } from '../../../src/shared/i18n/Translator.ts';
import { Store } from '../../../src/shared/lib/Store.ts';
import { fixture } from '../../helpers.ts';
import { data, draw, t, words } from '../builds/stages.ts';

const seat = { cellId: 1, championId: 'Zed', role: 'MIDDLE' };

function slot(side: Side, member: object) {
  const registry = new ServiceRegistry();
  registry.add(I18nService, new I18nService()).store.set({ translator: new Translator('en') });
  registry.add(DatabaseService, fixture<DatabaseService>({ store: new Store({ data }) }));
  registry.add(ChampSelectService, fixture<ChampSelectService>({}));
  const teams = side === 'ally' ? { allies: [member], enemies: [] } : { allies: [], enemies: [member] };
  const model = fixture<DraftModel>({ live: true, ...teams, allyBans: [], enemyBans: [] });
  const html = draw(registry, createElement(TeamColumn, { side, model, focus: null, opponent: null, target: null, onTarget: () => {} }));
  return {
    faded: html.includes('faded'), said: words(html).includes(t('draft.slotIntent', { role: t('role.MIDDLE') })),
    // Clicking it marks the enemy as the lane opponent.
    marks: html.includes('<button'),
  };
}

test('a champion only pointed at is told as an intent on either team, and is no opponent to mark yet', () => {
  for (const side of ['ally', 'enemy'] as const) {
    assert.deepStrictEqual(slot(side, { ...seat, hovering: true }), { faded: true, said: true, marks: false }, side);
    assert.deepStrictEqual(slot(side, { ...seat, hovering: false }), { faded: false, said: false, marks: side === 'enemy' }, side);
  }
});
