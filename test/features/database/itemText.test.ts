import { test } from 'vitest';
import assert from 'node:assert';
import { itemText } from '../../../src/features/database/itemText.ts';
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
