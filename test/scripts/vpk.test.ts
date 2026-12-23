import { test } from 'vitest';
import assert from 'node:assert';
import { crateVersion, toolVersion } from '../../scripts/lib/vpk.ts';

test('the vpk version is the exact version of the velopack crate', () => {
  const toml = '[dependencies]\r\ntauri = { version = "2" }\r\n# velopack = "=0.0.1"\r\nvelopack = "=1.2.161"\r\n';

  assert.strictEqual(crateVersion(toml), '1.2.161');
  assert.strictEqual(crateVersion('velopack = "=1.3.39-g8d2844f" # pinned'), '1.3.39-g8d2844f');
});

test('a version that is missing or not exact is refused', () => {
  for (const toml of ['', 'velopack = "1.2.161"', 'velopack = "=1.2"', '# velopack = "=1.2.161"']) {
    assert.throws(() => crateVersion(toml), /exact version/);
  }
});

test('the installed version is read from the list of global tools', () => {
  const list = 'Package Id      Version      Commands\n---------------\nvpkx            9.9.9        vpkx\nvpk             1.2.161      vpk';

  assert.strictEqual(toolVersion(list, 'vpk'), '1.2.161');
  assert.strictEqual(toolVersion('ID do Pacote      Versão       Comandos\r\n-----\r\n', 'vpk'), null);
});
