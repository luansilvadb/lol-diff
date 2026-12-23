import { test } from 'vitest';
import assert from 'node:assert';
import { nextVersion, parseArgs, releaseNotes } from '../../scripts/lib/releasePlan.ts';

test('a release is a patch unless asked otherwise', () => {
  assert.deepStrictEqual(parseArgs([]), { publishOnly: false, level: 'patch', dryRun: false });
  assert.deepStrictEqual(parseArgs(['minor', '--dry-run']), { publishOnly: false, level: 'minor', dryRun: true });
  assert.deepStrictEqual(parseArgs(['--dry-run', 'major']), { publishOnly: false, level: 'major', dryRun: true });
  assert.strictEqual(parseArgs(['publish']).publishOnly, true);
});

test('an unknown argument does not release anything', () => {
  for (const args of [['mnior'], ['minor', 'major'], ['--dryrun'], ['minor', '--force']]) {
    assert.throws(() => parseArgs(args), /usage/);
  }
});

test('the next version', () => {
  assert.strictEqual(nextVersion('0.16.0', 'patch'), '0.16.1');
  assert.strictEqual(nextVersion('0.16.9', 'minor'), '0.17.0');
  assert.strictEqual(nextVersion('0.16.9', 'major'), '1.0.0');
  assert.throws(() => nextVersion('0.16.0-beta.1', 'patch'), /not x\.y\.z/);
});

test('the notes list the commit titles without the release commits', () => {
  const notes = releaseNotes(['Fix the widget', 'Release v0.16.0', 'Add ação (#2)']);

  assert.strictEqual(notes, '- Fix the widget\n- Add ação (#2)');
  assert.strictEqual(releaseNotes(['Release v0.16.0']), '');
});
