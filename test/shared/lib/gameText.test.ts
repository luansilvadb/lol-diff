import { test } from 'vitest';
import assert from 'node:assert';
import { inOneLine } from '../../../src/shared/lib/gameText.ts';

test('lines put in one keep their sentences apart, without closing twice what is closed', () => {
  assert.strictEqual(inOneLine('Nos seguintes níveis:<br>Nível 5: +5 de Aceleração <br>Nível 11: reduz em 20%.'),
    'Nos seguintes níveis: Nível 5: +5 de Aceleração. Nível 11: reduz em 20%.');
  assert.strictEqual(inOneLine('Causa menos dano.<br><br>Duração: 1.5s<br/>Tempo de Recarga: 55s'), 'Causa menos dano. Duração: 1.5s. Tempo de Recarga: 55s');
  assert.strictEqual(inOneLine('Cura <b>a cada 5s.</b><br><speed>+1</speed> de Aceleração'), 'Cura <b>a cada 5s.</b> <speed>+1</speed> de Aceleração');
  assert.deepStrictEqual(['', 'Uma linha só'].map(inOneLine), ['', 'Uma linha só']);
});
