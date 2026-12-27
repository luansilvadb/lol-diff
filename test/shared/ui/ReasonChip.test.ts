// A reason of the details window: which way it pushes, without its number.
import { createElement } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import { test } from 'vitest';
import assert from 'node:assert';
import { ServiceRegistry, ServicesProvider } from '../../../src/shared/hooks/services.tsx';
import { I18nService } from '../../../src/shared/i18n/I18nService.ts';
import { Translator } from '../../../src/shared/i18n/Translator.ts';
import { ReasonChip } from '../../../src/shared/ui/ReasonChip.tsx';

test('a reason that hurts has a down arrow and an accessible label, without its number', () => {
  const registry = new ServiceRegistry();
  registry.add(I18nService, new I18nService()).store.set({ translator: new Translator('en') });
  const chip = createElement(ReasonChip, { reason: { key: 'draft.short.laterWeaker', delta: -0.8 }, labels: { helps: 'Helps the recommendation', hurts: 'Hurts the recommendation' } });
  const html = renderToStaticMarkup(createElement(ServicesProvider, { registry, children: chip }));

  assert.match(html, /role="img" aria-label="Hurts the recommendation">↓<\/span>/);
  assert.doesNotMatch(html, /0\.8/);
});
