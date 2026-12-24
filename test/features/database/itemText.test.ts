import { test } from 'vitest';
import assert from 'node:assert';
import { cleanItemText, itemText, shownDescription } from '../../../src/features/database/itemText.ts';
import fs from 'node:fs';
import path from 'node:path';
import { DATA_DIR } from '../../helpers.ts';

test('the stats become lines and each passive name joins its text', () => {
  const html = '<maintext><stats><attention>105</attention> de Poder<br><attention>50</attention> de Armadura</stats><br><br>'
    + '<active>Tempo Paralisado</active> (120s)<br>Entra em Estase por 2.5s.</maintext>';

  assert.deepStrictEqual(itemText(html, 'pt-BR'), {
    stats: ['<attention>105</attention> de Poder', '<attention>50</attention> de Armadura'],
    paragraphs: ['<active>Tempo Paralisado</active> (120s). Entra em Estase por 2,5s.'],
  });
});

test('a heading over several names keeps its line, and English keeps its decimal point', () => {
  const html = '<maintext><active>ATIVOS</active><br><passive>Um</passive><br>texto 2.5<br><br><br>fim</maintext>';

  assert.deepStrictEqual(itemText(html, 'en'), { stats: [], paragraphs: ['<active>ATIVOS</active><br><passive>Um</passive>. texto 2.5', 'fim'] });
});

test('every bundled item keeps all its words', () => {
  // Only the periods after the names may be new.
  const words = (html: string) => html.replace(/<[^>]*>/g, ' ').replace(/\./g, '').split(/\s+/).filter(Boolean).join(' ');
  const texts: { items: Record<string, { name: string; description?: string }> } = JSON.parse(fs.readFileSync(path.join(DATA_DIR, 'texts', 'en.json'), 'utf8'));
  for (const item of Object.values(texts.items)) {
    const { stats, paragraphs } = itemText(item.description || '', 'en');

    assert.strictEqual(words([...stats, ...paragraphs].join(' ')), words(item.description || ''), item.name);
  }
});

test('the source defects are left out or converted, and real figures stay', () => {
  assert.strictEqual(cleanItemText('<passive>A</passive> (0s)<br>x (0s) por alvo.'), '<passive>A</passive><br>x.');
  assert.strictEqual(cleanItemText('deals (0s) per target and (30s) here'), 'deals and (30s) here');
  assert.strictEqual(cleanItemText('lento por 0s. invisível for  seconds. por 0,5s'), 'lento. invisível. por 0,5s');
  assert.strictEqual(cleanItemText('dura 25000s ou 25000 seconds; 210s e 120 segundos; 1500 de ouro'), 'dura 25s ou 25 seconds; 210s e 120 segundos; 1500 de ouro');
});

test('no listed item keeps a defect, in either language', () => {
  const ids = [2510, 2520, 2522, 2524, 2525, 3084, 3109, 3142, 3146, 3173, 3174];
  for (const lang of ['pt-BR', 'en']) {
    const texts: { items: Record<string, { description?: string }> } = JSON.parse(fs.readFileSync(path.join(DATA_DIR, 'texts', `${lang}.json`), 'utf8'));
    for (const id of ids) {
      const clean = cleanItemText(texts.items[id]?.description || '');

      assert.doesNotMatch(clean, /\(0 ?s\)|\bpor 0 ?s\b|for {2,}seconds|\d{4,} ?(s\b|seconds|segundos)/, `${lang} ${id}`);
    }
  }
});

test('beside the effects only the stats of the description stay', () => {
  const description = '<maintext><stats><attention>45</attention> Attack Damage</stats><br><br><passive>A</passive><br>Deals damage.</maintext>';
  const effects = [{ name: 'A', text: 'Deals 40 damage.' }];

  assert.strictEqual(shownDescription({ description, effects }), '<stats><attention>45</attention> Attack Damage</stats>');
  assert.strictEqual(shownDescription({ description }), description);
  assert.strictEqual(shownDescription({ description, effects: [] }), description);
  assert.strictEqual(shownDescription({ description: '<maintext></maintext>', effects }), '');
  assert.strictEqual(shownDescription({}), '');
});
